// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 LedSync contributors
//! Philips Hue through the bridge's local REST API (v1). The bridge accepts about 10 light commands per
//! second in total, so each light gets an equal share. Each light sends from its own thread.
//! The bridge user is created once with the bridge's link button (see `pair`).

use super::{split_colour, ColorLight};
use crate::http;
use crate::i18n::t;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering::*};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};

/// bridge ip -> username, loaded from the settings.
pub static USERS: LazyLock<Mutex<HashMap<String, String>>> = LazyLock::new(Default::default);
/// bridge ip -> lights currently streaming on it, to share the bridge's rate.
static ACTIVE: LazyLock<Mutex<HashMap<String, i32>>> = LazyLock::new(Default::default);

struct Shared {
    bridge: String,
    light: String,
    stop: AtomicBool,
    want_rgb: AtomicI32,
    want_bright: AtomicI32,
    want_off: AtomicBool,
    error: Mutex<Option<String>>,
}

pub struct Hue {
    sh: Arc<Shared>,
    open: bool,
    disposed: bool,
}

impl Hue {
    pub fn new(bridge: &str, light: &str) -> Self {
        Hue {
            sh: Arc::new(Shared {
                bridge: bridge.into(), light: light.into(), stop: AtomicBool::new(false), want_rgb: AtomicI32::new(-1),
                want_bright: AtomicI32::new(-1), want_off: AtomicBool::new(false), error: Mutex::new(None),
            }),
            open: false,
            disposed: false,
        }
    }

    fn close(&mut self) {
        if !self.open {
            return;
        }
        self.open = false;
        self.sh.stop.store(true, SeqCst);
        if let Some(n) = ACTIVE.lock().unwrap().get_mut(&self.sh.bridge) {
            *n -= 1;
        }
    }
}

fn worker(sh: Arc<Shared>) {
    let (mut sent_rgb, mut sent_bright, mut sent_off, mut first) = (-1, -1, false, true);
    while !sh.stop.load(SeqCst) {
        let lights = ACTIVE.lock().unwrap().get(&sh.bridge).copied().unwrap_or(1).max(1);
        let interval = Duration::from_millis(100.max(lights as u64 * 100));
        let t0 = Instant::now();
        let (rgb, bri, off) = (sh.want_rgb.load(SeqCst), sh.want_bright.load(SeqCst), sh.want_off.load(SeqCst));
        let user = USERS.lock().unwrap().get(&sh.bridge).cloned();
        match user {
            None => {
                *sh.error.lock().unwrap() = Some(format!("Hue: bridge {}{}", sh.bridge,
                    t(" non associato (togli e riaggiungi la luce)", " not paired (remove and add the light again)")));
            }
            Some(u) if off != sent_off || first => {
                if put(&sh, &u, &format!("{{\"on\":{}}}", !off)) {
                    sent_off = off;
                    first = false;
                }
            }
            Some(u) if !off && rgb >= 0 && (rgb != sent_rgb || (bri - sent_bright).abs() >= 4) => {
                let (x, y) = xy(rgb);
                if put(&sh, &u, &format!("{{\"bri\":{bri},\"xy\":[{x:.4},{y:.4}],\"transitiontime\":1}}")) {
                    sent_rgb = rgb;
                    sent_bright = bri;
                }
            }
            _ => {}
        }
        if let Some(wait) = interval.checked_sub(t0.elapsed()) {
            std::thread::sleep(wait);
        }
    }
}

fn put(sh: &Shared, user: &str, body: &str) -> bool {
    let url = format!("http://{}/api/{user}/lights/{}/state", sh.bridge, sh.light);
    match http::put(&url, body, 1500) {
        Ok(reply) if reply.contains("\"error\"") => {
            let desc = reply.split("\"description\":\"").nth(1).and_then(|r| r.split('"').next()).unwrap_or(&reply).to_string();
            *sh.error.lock().unwrap() = Some(format!("Hue: {desc}"));
            false
        }
        Ok(_) => {
            *sh.error.lock().unwrap() = None;
            true
        }
        Err(e) => {
            *sh.error.lock().unwrap() = Some(format!("Hue {}: {e}", sh.bridge));
            false
        }
    }
}

impl ColorLight for Hue {
    fn open_async(&mut self) {
        if self.open || self.disposed {
            return;
        }
        self.open = true;
        let fresh = Arc::new(Shared {
            bridge: self.sh.bridge.clone(), light: self.sh.light.clone(), stop: AtomicBool::new(false),
            want_rgb: AtomicI32::new(self.sh.want_rgb.load(SeqCst)), want_bright: AtomicI32::new(self.sh.want_bright.load(SeqCst)),
            want_off: AtomicBool::new(self.sh.want_off.load(SeqCst)), error: Mutex::new(None),
        });
        let old = std::mem::replace(&mut self.sh, fresh);
        old.stop.store(true, SeqCst);
        *ACTIVE.lock().unwrap().entry(self.sh.bridge.clone()).or_insert(0) += 1;
        let sh = self.sh.clone();
        std::thread::Builder::new().name(format!("hue-{}", sh.light)).spawn(move || worker(sh)).ok();
    }

    fn is_open(&self) -> bool {
        self.open
    }

    fn show(&mut self, r: i32, g: i32, b: i32) {
        if !self.open {
            self.open_async();
        }
        let (bright, rgb) = split_colour(r, g, b, 254.0);
        self.sh.want_bright.store(bright, SeqCst);
        match rgb {
            Some(c) => self.sh.want_rgb.store(c, SeqCst),
            None if self.sh.want_rgb.load(SeqCst) < 0 => self.sh.want_rgb.store(0xFFFFFF, SeqCst),
            None => {}
        }
    }

    fn set_off(&mut self, off: bool) {
        if !self.open && !off {
            self.open_async();
        }
        self.sh.want_off.store(off, SeqCst);
    }

    fn error(&self) -> Option<String> {
        self.sh.error.lock().unwrap().clone()
    }

    fn dispose(&mut self) {
        self.disposed = true;
        self.close();
    }
}

impl Drop for Hue {
    fn drop(&mut self) {
        self.close();
    }
}

/// sRGB colour -> CIE xy (Philips' recommended conversion, wide-gamut matrix).
pub fn xy(rgb: i32) -> (f64, f64) {
    let lin = |c: f64| if c > 0.04045 { ((c + 0.055) / 1.055).powf(2.4) } else { c / 12.92 };
    let r = lin((rgb >> 16 & 255) as f64 / 255.0);
    let g = lin((rgb >> 8 & 255) as f64 / 255.0);
    let b = lin((rgb & 255) as f64 / 255.0);
    let x = r * 0.664511 + g * 0.154324 + b * 0.162028;
    let y = r * 0.283881 + g * 0.668433 + b * 0.047685;
    let z = r * 0.000088 + g * 0.072310 + b * 0.986039;
    let sum = x + y + z;
    if sum <= 0.0 { (0.3227, 0.329) } else { (x / sum, y / sum) }
}

/// Creates a bridge user; the link button on the bridge must have been pressed in the last 30 s.
pub fn pair(bridge: &str) -> Result<String, String> {
    let r = http::request("POST", &format!("http://{bridge}/api"), Some("{\"devicetype\":\"ledsync#windows\"}"), 3000)?;
    let v: Value = serde_json::from_str(&r.body).map_err(|_| r.body.clone())?;
    let first = &v[0];
    if let Some(u) = first["success"]["username"].as_str() {
        return Ok(u.to_string());
    }
    let desc = first["error"]["description"].as_str().unwrap_or(&r.body).to_string();
    if desc.contains("link button") {
        return Err(t("premi il pulsante rotondo sul bridge Hue e riprova entro 30 secondi",
            "press the round button on the Hue bridge and try again within 30 seconds").into());
    }
    Err(desc)
}

/// Colour-capable lights of a bridge: (id, name).
pub fn lights(bridge: &str, user: &str) -> Result<Vec<(String, String)>, String> {
    let v: Value = serde_json::from_str(&http::get(&format!("http://{bridge}/api/{user}/lights"), 3000)?).map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    if let Some(m) = v.as_object() {
        for (id, l) in m {
            if l["state"].get("xy").is_some() {
                out.push((id.clone(), l["name"].as_str().map(String::from).unwrap_or_else(|| format!("Hue {id}"))));
            }
        }
    }
    Ok(out)
}

pub fn power(bridge: &str, light: &str, on: bool) {
    let Some(user) = USERS.lock().unwrap().get(bridge).cloned() else { return };
    let _ = http::put(&format!("http://{bridge}/api/{user}/lights/{light}/state"), &format!("{{\"on\":{on}}}"), 2000);
}

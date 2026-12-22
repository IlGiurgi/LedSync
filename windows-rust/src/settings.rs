// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 LedSync contributors
//! Loads the live Tuning and the device list from the settings file and saves them back
//! (same keys as on Android and in the Java version for Windows).

use crate::effects::{GRADIENT_NAMES, NAMES};
use crate::lights::{host_of, hue};
use crate::prefs;
use crate::tuning::{self, Tuning};
use serde_json::{json, Map, Value};
use std::collections::{HashMap, HashSet};

pub const TUNING_KEYS: [&str; 8] = ["t_range", "t_bass", "t_mid", "t_treble", "t_gate", "t_decay", "t_beat", "t_delay"];
pub const SCENE_INT_KEYS: [&str; 6] = ["d_effect", "d_gradient", "d_hue", "d_blur", "d_roll", "d_speed"];

#[derive(Default)]
pub struct Settings {
    /// key -> "name|ledCount". Keys: "192.168.1.50" = WLED, "y:ip" Yeelight, "g:ip" Govee, "h:bridge#light" Hue.
    pub devices: Vec<(String, String)>,
    pub custom_names: Map<String, Value>,
}

fn obj(key: &str) -> Map<String, Value> {
    match serde_json::from_str::<Value>(&prefs::get_string(key, "{}")) {
        Ok(Value::Object(m)) => m,
        _ => Map::new(),
    }
}

fn string_set(key: &str) -> HashSet<String> {
    match serde_json::from_str::<Value>(&prefs::get_string(key, "[]")) {
        Ok(Value::Array(a)) => a.iter().map(|v| v.as_str().map(String::from).unwrap_or_else(|| v.to_string())).collect(),
        _ => HashSet::new(),
    }
}

fn int_map(key: &str, min: i64, max: i64) -> HashMap<String, i64> {
    obj(key)
        .into_iter()
        .filter_map(|(k, v)| {
            let n = v.as_i64().or_else(|| v.as_f64().map(|f| f as i64)).or_else(|| v.as_str().and_then(|s| s.parse().ok()))?;
            Some((k, n.clamp(min, max)))
        })
        .collect()
}

fn to_obj<V: Into<Value> + Clone>(m: &HashMap<String, V>) -> String {
    Value::Object(m.iter().map(|(k, v)| (k.clone(), v.clone().into())).collect()).to_string()
}

impl Settings {
    pub fn load() -> Self {
        let mut s = Settings::default();
        s.load_tuning();
        s.load_devices();
        s
    }

    /// Just the device list and names, without touching the live tuning.
    pub fn load_names_only() -> Self {
        let mut s = Settings::default();
        s.load_devices();
        s.custom_names = obj("dev_names");
        s
    }

    pub fn load_tuning(&mut self) {
        let i = |k: &str, d: i64| prefs::get_int(k, d);
        let b = |k: &str, d: bool| prefs::get_bool(k, d);
        let mut t = Tuning::default();
        t.range_db = i("t_range", 24) as f64;
        t.bass_db = i("t_bass", 0) as f64;
        t.mid_db = i("t_mid", 0) as f64;
        t.treble_db = i("t_treble", 0) as f64;
        t.gate = i("t_gate", 0) as f64;
        t.decay = i("t_decay", 75) as f64 / 100.0;
        t.beat_ratio = i("t_beat", 130) as f64 / 100.0;
        t.delay_ms = i("t_delay", 0) as i32;
        t.direct_mode = b("mode_direct", true);
        t.direct_effect = i("d_effect", 0).clamp(0, NAMES.len() as i64 - 1) as usize;
        t.hue = i("d_hue", 0) as i32;
        t.gradient = i("d_gradient", 0).clamp(0, GRADIENT_NAMES.len() as i64 - 1) as usize;
        t.mirror = b("d_mirror", true);
        t.additive = b("d_additive", true);
        t.blur = i("d_blur", 2) as i32;
        t.roll = i("d_roll", 0) as i32;
        t.scroll_speed = i("d_speed", 3) as i32;
        t.brightness = i("app_bri", 80) as f64 / 100.0;
        t.mic_mode = b("mic_mode", false);
        t.auto_cycle_sec = i("auto_cycle", 0) as i32;
        t.beat_colors = b("beat_colors", false);
        t.auto_off_min = i("auto_off", 0) as i32;
        t.drop_effects = b("drop_fx", true);
        t.clock_time_only = b("clock_time", false);
        t.clock_drop = i("clock_drop", 1).clamp(0, 2) as i32;
        t.chain = serde_json::from_str::<Vec<String>>(&prefs::get_string("dev_chain", "[]")).unwrap_or_default();
        t.disabled = string_set("dev_disabled");
        t.flipped = string_set("dev_flip");
        self.custom_names = obj("dev_names");
        {
            let mut users = hue::USERS.lock().unwrap();
            for (k, v) in obj("hue_users") {
                if let Some(u) = v.as_str() {
                    users.insert(k, u.to_string());
                }
            }
        }
        t.led_count = int_map("dev_leds", 1, 100000).into_iter().map(|(k, v)| (k, v as i32)).collect();
        t.matrix_width = int_map("dev_matrix", 1, 1000).into_iter().map(|(k, v)| (k, v as i32)).collect();
        t.device_brightness = int_map("dev_bri", 5, 100).into_iter().map(|(k, v)| (k, v as i32)).collect();
        t.device_effect = int_map("dev_effect", 0, NAMES.len() as i64 - 1).into_iter().map(|(k, v)| (k, v as usize)).collect();
        tuning::edit(|cur| *cur = t);
    }

    pub fn reset_audio_tuning(&mut self) {
        for k in TUNING_KEYS {
            prefs::remove(k);
        }
        self.load_tuning();
    }

    pub fn save_device_settings(&self) {
        let t = tuning::snapshot();
        let set = |s: &HashSet<String>| Value::Array(s.iter().map(|x| json!(x)).collect()).to_string();
        prefs::put("dev_disabled", set(&t.disabled));
        prefs::put("dev_flip", set(&t.flipped));
        prefs::put("dev_effect", to_obj(&t.device_effect.iter().map(|(k, v)| (k.clone(), *v as i64)).collect()));
        prefs::put("dev_bri", to_obj(&t.device_brightness));
        prefs::put("dev_leds", to_obj(&t.led_count));
        prefs::put("dev_matrix", to_obj(&t.matrix_width));
        prefs::put("dev_names", Value::Object(self.custom_names.clone()).to_string());
    }

    /// Saves the joined-strip order (Tuning::chain), same format as the phone: a JSON array of device keys.
    pub fn save_chain(&self) {
        let t = tuning::snapshot();
        prefs::put("dev_chain", Value::Array(t.chain.iter().map(|x| json!(x)).collect()).to_string());
    }

    pub fn save_hue_users(&self) {
        let users = hue::USERS.lock().unwrap().clone();
        prefs::put("hue_users", to_obj(&users));
    }

    pub fn load_devices(&mut self) {
        self.devices.clear();
        let o = obj("devices");
        if let Some(Value::Array(order)) = o.get("order") {
            for k in order.iter().filter_map(|v| v.as_str()) {
                let v = o.get(k).and_then(|v| v.as_str()).map(String::from).unwrap_or_else(|| format!("{k}|"));
                if !self.devices.iter().any(|(d, _)| d == k) {
                    self.devices.push((k.to_string(), v));
                }
            }
        }
    }

    pub fn save_devices(&self) {
        let mut o = Map::new();
        for (k, v) in &self.devices {
            o.insert(k.clone(), json!(v));
        }
        o.insert("order".into(), Value::Array(self.devices.iter().map(|(k, _)| json!(k)).collect()));
        prefs::put("devices", Value::Object(o).to_string());
    }

    pub fn device(&self, key: &str) -> Option<&str> {
        self.devices.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
    }

    pub fn set_device(&mut self, key: &str, value: String) {
        match self.devices.iter_mut().find(|(k, _)| k == key) {
            Some(d) => d.1 = value,
            None => self.devices.push((key.to_string(), value)),
        }
    }

    pub fn remove_device(&mut self, key: &str) {
        self.devices.retain(|(k, _)| k != key);
    }

    pub fn display_name(&self, key: &str) -> String {
        if let Some(n) = self.custom_names.get(key).and_then(|v| v.as_str()) {
            return n.to_string();
        }
        let n = self.device(key).map(|v| v.split('|').next().unwrap_or("").to_string()).unwrap_or_default();
        if n.is_empty() || n == key { host_of(key).to_string() } else { n }
    }

    /// Short kind label: "Yeelight", "Govee", "Philips Hue", "300 LED" or "WLED".
    pub fn kind(&self, key: &str) -> String {
        if key.starts_with("y:") {
            return "Yeelight".into();
        }
        if key.starts_with("g:") {
            return "Govee".into();
        }
        if key.starts_with("h:") {
            return "Philips Hue".into();
        }
        let info = self.device(key).unwrap_or("|");
        match info.split('|').nth(1) {
            Some(c) if !c.is_empty() && c != "0" => format!("{c} LED"),
            _ => "WLED".into(),
        }
    }

    // ---- favourites: effect + colours + shape, saved by name

    pub fn favourites(&self) -> Vec<Value> {
        match serde_json::from_str::<Value>(&prefs::get_string("favourites", "[]")) {
            Ok(Value::Array(a)) => a,
            _ => Vec::new(),
        }
    }

    pub fn save_favourite(&self, name: &str) {
        let t = tuning::snapshot();
        let mut all = self.favourites();
        all.push(json!({
            "name": name, "d_effect": t.direct_effect, "d_gradient": t.gradient, "d_hue": t.hue, "d_blur": t.blur,
            "d_roll": t.roll, "d_speed": t.scroll_speed, "d_mirror": t.mirror, "d_additive": t.additive,
        }));
        prefs::put("favourites", Value::Array(all).to_string());
    }

    pub fn delete_favourite(&self, index: usize) {
        let mut all = self.favourites();
        if index < all.len() {
            all.remove(index);
        }
        prefs::put("favourites", Value::Array(all).to_string());
    }

    pub fn apply_favourite(&mut self, f: &Value) {
        for k in SCENE_INT_KEYS {
            if let Some(v) = f.get(k).and_then(|v| v.as_i64()) {
                prefs::put(k, v);
            }
        }
        for k in ["d_mirror", "d_additive"] {
            if let Some(v) = f.get(k).and_then(|v| v.as_bool()) {
                prefs::put(k, v);
            }
        }
        prefs::put("mode_direct", true);
        self.load_tuning();
    }
}

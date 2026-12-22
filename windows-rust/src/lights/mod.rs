// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 LedSync contributors
//! Lights that show one colour at a time (Yeelight, Govee, Philips Hue), plus WLED's JSON API.

pub mod govee;
pub mod hue;
pub mod wled;
pub mod yeelight;

use std::time::{SystemTime, UNIX_EPOCH};

/// A light that shows one colour at a time. The effect is rendered on a few virtual pixels and the
/// average colour is sent. Implementations never block the audio thread.
pub trait ColorLight: Send {
    /// Shows a colour (0..255 each); brightness comes from the colour. Rate-limited by the implementation.
    fn show(&mut self, r: i32, g: i32, b: i32);
    /// Turns the light off (true) or back on (false).
    fn set_off(&mut self, off: bool);
    fn is_open(&self) -> bool;
    /// Starts connecting in the background if needed.
    fn open_async(&mut self);
    /// Last problem, or None.
    fn error(&self) -> Option<String>;
    /// A note for the status line (e.g. "slow mode").
    fn note(&self) -> Option<String> {
        None
    }
    /// Closes for good at the end of a run.
    fn dispose(&mut self);
}

/// "y:ip" = Yeelight, "g:ip" = Govee, "h:bridge#light" = Philips Hue.
pub fn for_key(key: &str) -> Option<Box<dyn ColorLight>> {
    if let Some(ip) = key.strip_prefix("y:") {
        return Some(Box::new(yeelight::Yeelight::new(ip)));
    }
    if let Some(ip) = key.strip_prefix("g:") {
        return Some(Box::new(govee::Govee::new(ip)));
    }
    if let Some(rest) = key.strip_prefix("h:") {
        let (bridge, light) = rest.split_once('#').unwrap_or((rest, "1"));
        return Some(Box::new(hue::Hue::new(bridge, light)));
    }
    None
}

pub fn is_color_key(key: &str) -> bool {
    key.starts_with("y:") || key.starts_with("g:") || key.starts_with("h:")
}

/// The address to show for a device key.
pub fn host_of(key: &str) -> &str {
    if !is_color_key(key) {
        return key;
    }
    let rest = &key[2..];
    rest.split('#').next().unwrap_or(rest)
}

/// Turns a one-colour light on or off over a fresh connection (the on/off switch next to each light).
pub fn power(key: &str, on: bool) {
    if let Some(ip) = key.strip_prefix("y:") {
        yeelight::power(ip, on);
    } else if let Some(ip) = key.strip_prefix("g:") {
        govee::power(ip, on);
    } else if let Some(rest) = key.strip_prefix("h:") {
        let (bridge, light) = rest.split_once('#').unwrap_or((rest, "1"));
        hue::power(bridge, light, on);
    }
}

pub fn now_ms() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0)
}

/// Splits a colour into a brightness 1..max_bright and a full-brightness colour, like the phone app does.
pub fn split_colour(r: i32, g: i32, b: i32, max_bright: f32) -> (i32, Option<i32>) {
    let max = r.max(g).max(b);
    if max < 4 {
        return (1, None);
    }
    let bright = 1.max((max_bright as i32).min(crate::jmath::roundf(max as f32 * max_bright / 255.0)));
    let rgb = ((r * 255 / max) << 16) | ((g * 255 / max) << 8) | (b * 255 / max);
    (bright, Some(rgb))
}

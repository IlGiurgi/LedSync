// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 LedSync contributors
//! WLED's JSON API.

use crate::http;
use serde_json::Value;

/// /json/info of a WLED, or None if it does not answer like one.
pub fn info(host: &str, timeout_ms: u64) -> Option<Value> {
    let v: Value = serde_json::from_str(&http::get(&format!("http://{host}/json/info"), timeout_ms).ok()?).ok()?;
    v.get("leds").is_some().then_some(v)
}

/// LED count from WLED's JSON API; 0 when it is not a WLED.
pub fn led_count(host: &str) -> i32 {
    info(host, 3000).and_then(|i| i["leds"]["count"].as_i64()).map(|c| c.max(0) as i32).unwrap_or(0)
}

/// WLED's own audio-reactive effects: (ids, labels, current effect id).
pub fn audio_effects(host: &str) -> Result<(Vec<i64>, Vec<String>, i64), String> {
    let json = |p: &str| -> Result<Value, String> {
        serde_json::from_str(&http::get(&format!("http://{host}{p}"), 3000)?).map_err(|e| e.to_string())
    };
    let names = json("/json/eff")?;
    let data = json("/json/fxdata")?;
    let state = json("/json/state")?;
    let info = json("/json/info")?;
    let is_matrix = info["leds"].get("matrix").is_some();
    let current = state["seg"].get(0).and_then(|s| s["fx"].as_i64()).unwrap_or(-1);
    let (names, data) = (names.as_array().cloned().unwrap_or_default(), data.as_array().cloned().unwrap_or_default());
    let mut ids = Vec::new();
    let mut labels = Vec::new();
    for i in 0..names.len().min(data.len()) {
        // fxdata entry: "sliders;colors;palette;flags;defaults", flags e.g. "1v", "01f", "2f"
        let d = data[i].as_str().unwrap_or("");
        let flags = d.split(';').nth(3).unwrap_or("");
        let only_2d = flags.contains('2') && !flags.contains('1');
        if only_2d && !is_matrix {
            continue;
        }
        let name = names[i].as_str().unwrap_or("");
        if name.starts_with("RSVD") || name == "-" {
            continue;
        }
        if flags.contains('v') || flags.contains('f') {
            ids.push(i as i64);
            labels.push(format!("{name}  {}", if flags.contains('f') { "♫" } else { "♪" }));
        }
    }
    Ok((ids, labels, current))
}

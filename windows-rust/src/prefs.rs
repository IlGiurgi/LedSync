// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 LedSync contributors
//! Settings file, %APPDATA%\LedSync\settings.json, with the same keys as the Android app and the earlier
//! Java version for Windows (so an update keeps everything). Every change is written at once, through a
//! temporary file so a crash never leaves half a file.

use serde_json::{Map, Value};
use std::path::PathBuf;
use std::sync::{LazyLock, Mutex};

pub fn dir() -> PathBuf {
    let base = std::env::var_os("APPDATA").or_else(|| std::env::var_os("HOME")).unwrap_or_else(|| ".".into());
    PathBuf::from(base).join("LedSync")
}

static DATA: LazyLock<Mutex<Map<String, Value>>> = LazyLock::new(|| {
    let m = std::fs::read_to_string(dir().join("settings.json"))
        .ok()
        .and_then(|s| serde_json::from_str::<Value>(&s).ok())
        .and_then(|v| if let Value::Object(m) = v { Some(m) } else { None })
        .unwrap_or_default();
    Mutex::new(m)
});

pub fn get_int(k: &str, def: i64) -> i64 {
    match DATA.lock().unwrap().get(k) {
        Some(Value::Number(n)) => n.as_i64().or_else(|| n.as_f64().map(|f| f as i64)).unwrap_or(def),
        Some(Value::String(s)) => s.trim().parse::<f64>().map(|f| f as i64).unwrap_or(def),
        _ => def,
    }
}

pub fn get_bool(k: &str, def: bool) -> bool {
    match DATA.lock().unwrap().get(k) {
        Some(Value::Bool(b)) => *b,
        Some(Value::String(s)) if s.eq_ignore_ascii_case("true") => true,
        Some(Value::String(s)) if s.eq_ignore_ascii_case("false") => false,
        _ => def,
    }
}

pub fn get_string(k: &str, def: &str) -> String {
    match DATA.lock().unwrap().get(k) {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Null) | None => def.to_string(),
        Some(v) => v.to_string(),
    }
}

pub fn put(k: &str, v: impl Into<Value>) {
    let mut d = DATA.lock().unwrap();
    d.insert(k.to_string(), v.into());
    save(&d);
}

pub fn remove(k: &str) {
    let mut d = DATA.lock().unwrap();
    d.remove(k);
    save(&d);
}

fn save(d: &Map<String, Value>) {
    let dir = dir();
    let _ = std::fs::create_dir_all(&dir);
    let tmp = dir.join("settings.json.tmp");
    let text = serde_json::to_string_pretty(&Value::Object(d.clone())).unwrap_or_default();
    if std::fs::write(&tmp, text).is_ok() {
        if let Err(e) = std::fs::rename(&tmp, dir.join("settings.json")) {
            eprintln!("settings not saved: {e}");
        }
    }
}

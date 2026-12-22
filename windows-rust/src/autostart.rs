// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 LedSync contributors
//! "Start with Windows": a value in HKCU\...\Run that opens LedSync next to the clock (--tray).

#[cfg(windows)]
mod imp {
    use winreg::enums::{HKEY_CURRENT_USER, KEY_READ, KEY_WRITE};
    use winreg::RegKey;
    const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

    pub fn is_on() -> bool {
        RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags(RUN, KEY_READ)
            .and_then(|k| k.get_value::<String, _>("LedSync")).is_ok()
    }

    pub fn set(on: bool) -> bool {
        let Ok(k) = RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags(RUN, KEY_READ | KEY_WRITE) else { return false };
        if on {
            let Ok(exe) = std::env::current_exe() else { return false };
            k.set_value("LedSync", &format!("\"{}\" --tray", exe.display())).is_ok()
        } else {
            k.delete_value("LedSync").is_ok() || !is_on()
        }
    }
}

#[cfg(not(windows))]
mod imp {
    pub fn is_on() -> bool {
        false
    }
    pub fn set(_on: bool) -> bool {
        false
    }
}

pub use imp::{is_on, set};

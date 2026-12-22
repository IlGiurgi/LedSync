// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 LedSync contributors
//! Interface language: chosen in the app ("lang" = it / en), otherwise the Windows language.

use std::sync::atomic::{AtomicBool, Ordering};

static IT: AtomicBool = AtomicBool::new(false);

pub fn init(choice: &str) {
    let it = match choice {
        "it" => true,
        "en" => false,
        _ => system_is_italian(),
    };
    IT.store(it, Ordering::Relaxed);
}

pub fn is_it() -> bool {
    IT.load(Ordering::Relaxed)
}

/// The Italian or English text.
pub fn t(it: &'static str, en: &'static str) -> &'static str {
    if is_it() { it } else { en }
}

/// Same, for (it, en) pairs kept in tables.
pub fn p(pair: (&'static str, &'static str)) -> &'static str {
    t(pair.0, pair.1)
}

#[cfg(windows)]
fn system_is_italian() -> bool {
    unsafe extern "system" {
        fn GetUserDefaultUILanguage() -> u16;
    }
    // primary language id 0x10 = Italian
    (unsafe { GetUserDefaultUILanguage() } & 0x3ff) == 0x10
}

#[cfg(not(windows))]
fn system_is_italian() -> bool {
    std::env::var("LANG").map(|l| l.starts_with("it")).unwrap_or(false)
}

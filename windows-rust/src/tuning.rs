// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 LedSync contributors
//! Live settings, written by the window and read every frame (the Rust twin of Tuning.java).

use std::collections::{HashMap, HashSet};
use std::sync::{LazyLock, RwLock};

#[derive(Clone, Debug)]
pub struct Tuning {
    /// Dynamic range (dB) mapped onto 0..255. Smaller = more contrast.
    pub range_db: f64,
    /// Extra gain (dB) for bass, mids and treble.
    pub bass_db: f64,
    pub mid_db: f64,
    pub treble_db: f64,
    /// Values below this (0..255) are cut to zero.
    pub gate: f64,
    /// How slowly lights fall after a hit: 0.5 = fast, 0.95 = slow.
    pub decay: f64,
    /// Bass must exceed its average by this ratio to count as a beat.
    pub beat_ratio: f64,
    /// Packets are held back this long, to line up with a Bluetooth speaker's delay.
    pub delay_ms: i32,
    /// true = the app computes the effect; false = WLED effects via sound sync.
    pub direct_mode: bool,
    pub direct_effect: usize,
    pub hue: i32,
    pub gradient: usize,
    pub mirror: bool,
    pub blur: i32,
    pub roll: i32,
    pub additive: bool,
    pub scroll_speed: i32,
    pub brightness: f64,
    pub mic_mode: bool,
    pub auto_cycle_sec: i32,
    pub beat_colors: bool,
    /// Build-ups make the lights calmer and darker, drops flash white (see drops.rs).
    pub drop_effects: bool,
    /// Italian 11x10 word clock: effects only on the letters of the time, the whole clock on drops.
    pub clock_time_only: bool,
    /// Word clock on a drop or a comeback: CLOCK_DROP_OFF, CLOCK_DROP_SHOW (whole clock lit) or CLOCK_DROP_EFFECT (effect everywhere 5 s).
    pub clock_drop: i32,
    pub auto_off_min: i32,
    pub disabled: HashSet<String>,
    pub device_effect: HashMap<String, usize>,
    pub device_brightness: HashMap<String, i32>,
    pub flipped: HashSet<String>,
    pub led_count: HashMap<String, i32>,
    pub matrix_width: HashMap<String, i32>,
    /// Lights joined into one long strip, in the order the effect travels through them; empty = not joined.
    pub chain: Vec<String>,
}

pub const CLOCK_DROP_OFF: i32 = 0;
pub const CLOCK_DROP_SHOW: i32 = 1;
pub const CLOCK_DROP_EFFECT: i32 = 2;

impl Default for Tuning {
    fn default() -> Self {
        Tuning {
            range_db: 24.0, bass_db: 0.0, mid_db: 0.0, treble_db: 0.0, gate: 0.0, decay: 0.75, beat_ratio: 1.3,
            delay_ms: 0, direct_mode: true, direct_effect: 0, hue: 0, gradient: 0, mirror: true, blur: 2, roll: 0,
            additive: true, scroll_speed: 3, brightness: 0.8, mic_mode: false, auto_cycle_sec: 0, beat_colors: false,
            drop_effects: true, clock_time_only: false, clock_drop: CLOCK_DROP_SHOW, auto_off_min: 0, disabled: HashSet::new(), device_effect: HashMap::new(), device_brightness: HashMap::new(),
            flipped: HashSet::new(), led_count: HashMap::new(), matrix_width: HashMap::new(),
            chain: Vec::new(),
        }
    }
}

impl Tuning {
    pub fn effect_for(&self, key: &str) -> usize {
        self.device_effect.get(key).copied().unwrap_or(self.direct_effect)
    }
}

pub static TUNING: LazyLock<RwLock<Tuning>> = LazyLock::new(|| RwLock::new(Tuning::default()));

/// A copy of the current settings (the sync loop takes one per frame).
pub fn snapshot() -> Tuning {
    TUNING.read().unwrap().clone()
}

/// Changes the settings in place.
pub fn edit<R>(f: impl FnOnce(&mut Tuning) -> R) -> R {
    f(&mut TUNING.write().unwrap())
}

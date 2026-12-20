// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 LedSync contributors
//! Several lights joined into one long virtual strip (Tuning::chain, in order), the twin of LightChain.java:
//! the effect is rendered once on the sum of their lengths and every light gets its own piece, so a meteor
//! leaves one strip and enters the next. A one-colour lamp counts as LAMP_PIXELS pixels.

use crate::analyzer::Frame;
use crate::effects::DirectEffects;
use crate::tuning::Tuning;
use std::collections::HashMap;

/// Length of a one-colour lamp (Yeelight, Govee, Hue) inside the joined strip.
pub const LAMP_PIXELS: usize = 30;

#[derive(Default)]
pub struct LightChain {
    fx: DirectEffects,
    keys: Vec<String>,
    offset: HashMap<String, usize>,
    pixels: Vec<u8>,
    total: usize,
}

impl LightChain {
    /// Starts a new frame: add the lights that take part now, in chain order, then call render.
    pub fn begin(&mut self) {
        self.keys.clear();
        self.offset.clear();
        self.total = 0;
    }

    pub fn add(&mut self, key: &str, leds: usize) {
        if leds == 0 || self.offset.contains_key(key) {
            return;
        }
        self.keys.push(key.to_string());
        self.offset.insert(key.to_string(), self.total);
        self.total += leds;
    }

    /// Joining needs at least two lights; with fewer every light just runs its own effect.
    pub fn active(&self) -> bool {
        self.keys.len() >= 2
    }

    /// Renders the effect of the first light on the whole joined strip.
    pub fn render(&mut self, frame: &Frame, hue: f64, tu: &Tuning) {
        if !self.active() {
            return;
        }
        if self.pixels.len() != self.total * 3 {
            self.pixels = vec![0; self.total * 3];
        }
        self.fx.update(frame, tu);
        let effect = tu.effect_for(&self.keys[0]);
        self.fx.render(effect, self.total, hue, tu, &mut self.pixels);
        self.fx.apply_drop(&mut self.pixels, self.total); // build-up and drop on the whole joined strip at once
    }

    /// Copies this light's piece of the joined strip into its own frame; false if it is not joined now.
    pub fn fill(&self, key: &str, out: &mut [u8], leds: usize) -> bool {
        if !self.active() {
            return false;
        }
        let Some(&at) = self.offset.get(key) else { return false };
        let n = leds.min(self.total - at) * 3;
        out[..n].copy_from_slice(&self.pixels[at * 3..at * 3 + n]);
        true
    }
}

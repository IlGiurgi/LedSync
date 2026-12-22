// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 LedSync contributors
//! Tempo (BPM) and beat clock from the audio, 50 frames per second (port of BeatTracker.java).

use crate::jmath::round;

const FPS: f64 = 50.0;
const N: usize = 512; // ~10 s of history
const MIN_LAG: usize = 16;
const MAX_LAG: usize = 50; // 187..60 BPM

#[derive(Clone)]
pub struct BeatTracker {
    onset: Vec<f64>,
    pos: usize,
    frame: i64,
    prev_log: Vec<f64>,
    flux_mean: f64,
    /// Tempo in BPM (0 = not sure yet).
    pub bpm: f64,
    /// 0..1: how clear the beat is.
    pub confidence: f64,
    /// True on the frame of each predicted beat (only when confident).
    pub tick: bool,
    /// Counts beats; beat_index % 4 == 0 is roughly the first beat of a bar.
    pub beat_index: i64,
    /// 0..1 position inside the current beat.
    pub phase: f64,
    period: f64,
    next_beat: f64,
}

impl Default for BeatTracker {
    fn default() -> Self {
        BeatTracker {
            onset: vec![0.0; N], pos: 0, frame: 0, prev_log: Vec::new(), flux_mean: 0.0, bpm: 0.0, confidence: 0.0,
            tick: false, beat_index: 0, phase: 0.0, period: 0.0, next_beat: -1.0,
        }
    }
}

impl BeatTracker {
    pub fn process(&mut self, power: &[f64], bin_hz: f64, silent: bool) {
        let lo = 1.max((40.0 / bin_hz) as usize);
        let hi = (power.len() - 1).min((4000.0 / bin_hz) as usize);
        if self.prev_log.is_empty() {
            self.prev_log = vec![0.0; power.len()];
        }
        let mut flux = 0.0;
        for k in lo..=hi {
            let l = (power[k] * 1e-3).ln_1p();
            let d = l - self.prev_log[k];
            if d > 0.0 {
                flux += d;
            }
            self.prev_log[k] = l;
        }
        self.flux_mean += (flux - self.flux_mean) * 0.1;
        let o = if silent { 0.0 } else { (flux - self.flux_mean).max(0.0) };
        self.onset[self.pos] = o;
        self.pos = (self.pos + 1) % N;
        self.frame += 1;
        if silent {
            self.confidence *= 0.98;
        }
        if self.frame % 25 == 0 && self.frame >= 200 {
            self.estimate();
        }
        self.run_clock();
    }

    /// Onset `back` frames ago (0 = newest).
    fn at(&self, back: usize) -> f64 {
        let i = (self.pos as i64 - 1 - back as i64).rem_euclid(N as i64) as usize;
        self.onset[i]
    }

    fn estimate(&mut self) {
        let energy: f64 = self.onset.iter().map(|o| o * o).sum();
        if energy <= 1e-9 {
            self.confidence *= 0.8;
            return;
        }
        let mut acf = [0.0f64; MAX_LAG + 2];
        for lag in MIN_LAG - 1..=MAX_LAG + 1 {
            let mut s = 0.0;
            for i in 0..N - lag {
                s += self.at(i) * self.at(i + lag);
            }
            acf[lag] = s / (N - lag) as f64;
        }
        let norm = energy / N as f64;
        let mut best: i64 = -1;
        let mut best_score = 0.0;
        for lag in MIN_LAG..=MAX_LAG {
            if acf[lag] < acf[lag - 1] || acf[lag] < acf[lag + 1] {
                continue;
            }
            let bpm_here = 60.0 * FPS / lag as f64;
            let oct = (bpm_here / 120.0).ln() / 2f64.ln();
            let score = acf[lag] * (-0.5 * oct * oct / 0.5).exp();
            if score > best_score {
                best_score = score;
                best = lag as i64;
            }
        }
        if best < 0 {
            self.confidence *= 0.9;
            return;
        }
        let best = best as usize;
        let (a, b, c) = (acf[best - 1], acf[best], acf[best + 1]);
        let den = a - 2.0 * b + c;
        let lag_f = best as f64 + if den.abs() > 1e-12 { 0.5 * (a - c) / den } else { 0.0 };
        let conf = (acf[best] / norm).clamp(0.0, 1.0);
        self.confidence = self.confidence * 0.6 + conf * 0.4;

        let mut new_period = lag_f;
        if self.period > 0.0 && (new_period - self.period).abs() / self.period < 0.08 {
            new_period = self.period * 0.7 + new_period * 0.3;
        }
        self.period = new_period;
        self.bpm = 60.0 * FPS / self.period;

        let p = round(self.period) as usize;
        let mut best_sum = -1.0;
        let mut best_off = 0usize;
        for off in 0..p {
            let mut s = 0.0;
            for k in 0..8 {
                let back = round(off as f64 + k as f64 * self.period) as usize;
                if back >= N {
                    break;
                }
                s += self.at(back) + 0.5 * if back > 0 { self.at(back - 1) } else { 0.0 } + 0.5 * self.at(back + 1);
            }
            if s > best_sum {
                best_sum = s;
                best_off = off;
            }
        }
        let last_beat = (self.frame - 1 - best_off as i64) as f64;
        let mut predicted = last_beat + self.period;
        while predicted < self.frame as f64 {
            predicted += self.period;
        }
        if self.next_beat < 0.0 {
            self.next_beat = predicted;
        } else {
            let mut diff = predicted - self.next_beat;
            diff -= round(diff / self.period) as f64 * self.period;
            self.next_beat += diff * 0.35;
        }
    }

    fn run_clock(&mut self) {
        self.tick = false;
        if self.period <= 0.0 || self.next_beat < 0.0 {
            return;
        }
        let frame = self.frame as f64;
        if frame >= self.next_beat {
            while self.next_beat <= frame {
                self.next_beat += self.period;
            }
            if self.confidence >= 0.25 {
                self.tick = true;
                self.beat_index += 1;
            }
        }
        self.phase = (1.0 - (self.next_beat - frame) / self.period).clamp(0.0, 1.0);
    }

    pub fn confident(&self) -> bool {
        self.confidence >= 0.25 && self.bpm > 0.0
    }
}

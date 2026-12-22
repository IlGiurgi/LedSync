// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 LedSync contributors
//! Finds the "drop" in dance music (the Rust twin of DropDetector.java): the bass and kick go away for a
//! while (a build-up or a breakdown), the music keeps playing and often grows, then the bass comes back all
//! at once. Also counts "comebacks": the bass back with a punch after a short break. Runs at 50 frames/s.

pub const NORMAL: i32 = 0;
pub const BUILD: i32 = 1;
pub const DROP: i32 = 2;

const GAP_DB: f64 = 6.0;
const JUMP_DB: f64 = 8.0;
const RETURN_DB: f64 = 3.0;
const MIN_GAP: i32 = 100; // 2 s of missing bass before a drop can happen
const WARMUP: i32 = 400; // 8 s of music before the reference is trusted
const DROP_FRAMES: i32 = 150; // the drop "lasts" 3 s for the lights
const COOLDOWN: i32 = 750; // at most one drop every 15 s
const LIFT_GAP_DB: f64 = 8.0;
const LIFT_JUMP_DB: f64 = 8.0;
const FLOOR_DB: f64 = 25.0;
const LIFT_WARMUP: i32 = 200;
const LIFT_COOLDOWN: i32 = 750;
const BACK_FRAMES: i32 = 1;
/// Only music with a steady beat has drops: the tempo tracker must have been this sure while the bass was there.
const MIN_BEAT_CONFIDENCE: f64 = 0.40;
/// How long the bass must be gone, in bars of 4 beats.
const DROP_BARS: f64 = 3.0;
const LIFT_BARS: f64 = 1.5;

#[derive(Clone)]
pub struct DropDetector {
    /// NORMAL, BUILD or DROP.
    pub state: i32,
    /// 0..1 during a build-up: how close the drop probably is.
    pub progress: f64,
    /// Frames since the last drop (large when there was none).
    pub since_drop: i32,
    /// Number of drops found since the start.
    pub count: i32,
    /// Number of comebacks (every drop, plus the bass back with a punch after a short break).
    pub lifts: i32,
    bass_mid: f64, beat_conf: f64, beat_bpm: f64,
    lift_gap: i32, back_frames: i32, since_lift: i32,
    bass_fast: f64, bass_short: f64, bass_ref: f64, high_short: f64, vol_short: f64,
    gap_bass_sum: f64, gap_high_start: f64, gap_vol_start: f64,
    gap_frames: i32, music_frames: i32, silent_frames: i32,
    primed: bool,
}

impl Default for DropDetector {
    fn default() -> Self {
        DropDetector {
            state: NORMAL, progress: 0.0, since_drop: 100000, count: 0, lifts: 0, bass_mid: 0.0, beat_conf: 0.0, beat_bpm: 0.0,
            lift_gap: 0, back_frames: 0, since_lift: 100000, bass_fast: 0.0, bass_short: 0.0, bass_ref: 0.0, high_short: 0.0,
            vol_short: 0.0, gap_bass_sum: 0.0, gap_high_start: 0.0, gap_vol_start: 0.0, gap_frames: 0, music_frames: 0,
            silent_frames: 0, primed: false,
        }
    }
}

impl DropDetector {
    /// Frames (50 per second) for this many bars at the tempo heard before the gap; 2.2 s per bar if unknown.
    fn bar_frames(&self, bars: f64) -> i32 {
        let bar = if self.beat_bpm >= 60.0 { 4.0 * 60.0 / self.beat_bpm } else { 2.2 };
        crate::jmath::round(bars * bar * 50.0) as i32
    }

    pub fn process(&mut self, band_db: &[f64; 16], vol_db: f64, silent: bool, bpm: f64, confidence: f64) {
        self.since_drop += 1;
        self.since_lift += 1;
        if self.state == DROP && self.since_drop >= DROP_FRAMES {
            self.state = NORMAL;
        }
        if silent {
            // a pause (end of a song): start over, the next song's bass is not a drop
            self.silent_frames += 1;
            if self.silent_frames > 50 {
                self.primed = false;
                self.music_frames = 0;
                self.end_gap();
                self.lift_gap = 0;
                self.back_frames = 0;
            }
            self.progress *= 0.95;
            return;
        }
        self.silent_frames = 0;
        let mut bass = sum_db(band_db, 0, 2);
        let high = sum_db(band_db, 11, 15);
        if !self.primed {
            self.bass_fast = bass;
            self.bass_short = bass;
            self.bass_mid = bass;
            self.bass_ref = bass;
            self.high_short = high;
            self.vol_short = vol_db;
            self.primed = true;
        }
        // a bar without bass reads -90 dB: floor it under the usual level so short breaks are not long gaps
        bass = bass.max(self.bass_ref - FLOOR_DB);
        self.bass_fast += (bass - self.bass_fast) * 0.4;
        self.bass_short += (bass - self.bass_short) * 0.02;
        self.bass_mid += (bass - self.bass_mid) * 0.08;
        self.high_short += (high - self.high_short) * 0.02;
        self.vol_short += (vol_db - self.vol_short) * 0.02;
        self.music_frames += 1;

        self.back_frames = if self.bass_fast > self.bass_ref - RETURN_DB { self.back_frames + 1 } else { 0 };
        // the beat as it was while the bass played: the tracker may lose it during a break
        if self.gap_frames == 0 && self.lift_gap == 0 {
            self.beat_conf += (confidence - self.beat_conf) * 0.05;
            if confidence > 0.3 && bpm > 0.0 {
                self.beat_bpm = bpm;
            }
        }
        let rhythmic = self.beat_conf >= MIN_BEAT_CONFIDENCE;
        if self.lift_gap > 0 && self.back_frames > 0 {
            if rhythmic && self.lift_gap >= self.bar_frames(LIFT_BARS) && self.since_lift > LIFT_COOLDOWN
                && self.bass_fast - self.bass_mid > LIFT_JUMP_DB
            {
                self.lifts += 1;
                self.since_lift = 0;
            }
            self.lift_gap = 0;
        } else if self.music_frames > LIFT_WARMUP && self.bass_mid < self.bass_ref - LIFT_GAP_DB {
            self.lift_gap += 1;
        } else if self.bass_mid > self.bass_ref - LIFT_GAP_DB + 2.0 {
            self.lift_gap = 0;
        }

        let missing = self.music_frames > WARMUP && self.bass_short < self.bass_ref - GAP_DB;
        if self.gap_frames > 0 || missing {
            if self.gap_frames == 0 {
                self.gap_high_start = self.high_short;
                self.gap_vol_start = self.vol_short;
                self.gap_bass_sum = 0.0;
            }
            let gap_bass = self.gap_bass_sum / self.gap_frames.max(1) as f64;
            if rhythmic && self.gap_frames >= MIN_GAP.max(self.bar_frames(DROP_BARS)) && self.since_drop > COOLDOWN
                && self.bass_fast > self.bass_ref - RETURN_DB && self.bass_fast - gap_bass.max(self.bass_short) > JUMP_DB
            {
                self.state = DROP;
                self.since_drop = 0;
                self.count += 1;
                if self.since_lift > 25 {
                    self.lifts += 1;
                    self.since_lift = 0;
                }
                self.end_gap();
                self.bass_short = self.bass_fast;
                return;
            }
            if self.bass_short > self.bass_ref - RETURN_DB || self.back_frames >= BACK_FRAMES {
                self.end_gap();
            } else {
                self.gap_frames += 1;
                self.gap_bass_sum += self.bass_fast;
                if self.gap_frames > 1500 {
                    self.bass_ref += (self.bass_short - self.bass_ref) * 0.001;
                }
                if self.gap_frames >= MIN_GAP && rhythmic {
                    let rise = (self.high_short - self.gap_high_start).max(self.vol_short - self.gap_vol_start);
                    let p = 0.5 * 1.0f64.min((self.gap_frames - MIN_GAP) as f64 / 600.0) + 0.5 * clamp01(rise / 8.0);
                    self.progress += (p - self.progress) * 0.05;
                    if self.state != DROP {
                        self.state = BUILD;
                    }
                }
            }
        } else {
            self.bass_ref += (self.bass_short - self.bass_ref) * 0.0017;
            if self.bass_short > self.bass_ref {
                self.bass_ref += (self.bass_short - self.bass_ref) * 0.01;
            }
        }
        if self.state != BUILD {
            self.progress *= 0.9;
        }
    }

    /// True for 3 s after a drop or a comeback, for the status line.
    pub fn lift_recent(&self) -> bool {
        self.since_lift < DROP_FRAMES
    }

    fn end_gap(&mut self) {
        self.gap_frames = 0;
        if self.state == BUILD {
            self.state = NORMAL;
        }
    }
}

fn sum_db(db: &[f64; 16], from: usize, to: usize) -> f64 {
    let mut p = 0.0;
    for d in &db[from..=to] {
        p += 10f64.powf(d / 10.0);
    }
    10.0 * (p + 1e-14).log10()
}

fn clamp01(v: f64) -> f64 {
    if v < 0.0 { 0.0 } else if v > 1.0 { 1.0 } else { v }
}

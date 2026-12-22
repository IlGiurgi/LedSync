// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 LedSync contributors
//! Turns 20 ms blocks of mono PCM into levels, bands and WLED "UDP Sound Sync" v2 packets
//! (port of AudioAnalyzer.java, same numbers).

use crate::beat::BeatTracker;
use crate::drops::DropDetector;
use crate::jmath::round;
use crate::tuning::Tuning;

pub const PACKET_SIZE: usize = 44;
pub const FFT_SIZE: usize = 2048;
const BAND_EDGES: [f64; 17] = [43., 86., 129., 216., 301., 430., 560., 818., 1120., 1421., 1895., 2412., 3015., 3704., 4479., 7106., 9259.];
const SILENCE_DB: f64 = -70.0;
const MEAN_ALPHA: f64 = 0.03;

/// The analysis of one 20 ms frame, as the effects and the window read it.
#[derive(Clone, Default)]
pub struct Frame {
    pub band_db: [f64; 16],
    pub vol_db: f64,
    pub silent: bool,
    pub power: Vec<f64>,
    pub bin_hz: f64,
    pub major_peak_hz: f32,
    pub peak: bool,
    pub bands: [i32; 16],
    pub bpm_confident: bool,
    pub bpm: f64,
    pub tick: bool,
    pub beat_index: i64,
    pub phase: f64,
    /// Build-up / drop detector: state (drops::NORMAL, BUILD, DROP), build-up progress 0..1, drops and comebacks so far,
    /// and whether a drop or comeback happened in the last 3 s.
    pub drop_state: i32,
    pub drop_progress: f64,
    pub drop_count: i32,
    pub drop_lifts: i32,
    pub drop_recent: bool,
}

#[derive(Clone)]
pub struct AudioAnalyzer {
    ring: Vec<f64>,
    ring_pos: usize,
    window: Vec<f64>,
    re: Vec<f64>,
    im: Vec<f64>,
    band_lo: [usize; 16],
    band_hi: [usize; 16],
    bands: [f64; 16],
    band_mean: [f64; 16],
    vol_mean: f64,
    primed: bool,
    vol_smooth: f64,
    bass_avg: f64,
    frames_since_peak: i64,
    frame_counter: u8,
    // last results
    pub last_bands: [i32; 16],
    pub last_volume: f32,
    pub last_peak: bool,
    pub last_major_peak_hz: f32,
    pub last_band_db: [f64; 16],
    pub last_vol_db: f64,
    pub last_silent: bool,
    /// FFT power spectrum of the last frame, FFT_SIZE/2 bins.
    pub last_power: Vec<f64>,
    pub bin_hz: f64,
    pub beats: BeatTracker,
    /// Build-ups and drops, updated every frame.
    pub drops: DropDetector,
}

impl AudioAnalyzer {
    pub fn new(sample_rate: u32) -> Self {
        let bin_hz = sample_rate as f64 / FFT_SIZE as f64;
        let window = (0..FFT_SIZE).map(|i| 0.5 - 0.5 * (2.0 * std::f64::consts::PI * i as f64 / (FFT_SIZE - 1) as f64).cos()).collect();
        let mut band_lo = [0usize; 16];
        let mut band_hi = [0usize; 16];
        for b in 0..16 {
            band_lo[b] = 1.max(round(BAND_EDGES[b] / bin_hz) as usize);
            band_hi[b] = (band_lo[b] + 1).max(round(BAND_EDGES[b + 1] / bin_hz) as usize);
        }
        AudioAnalyzer {
            ring: vec![0.0; FFT_SIZE], ring_pos: 0, window, re: vec![0.0; FFT_SIZE], im: vec![0.0; FFT_SIZE], band_lo, band_hi,
            bands: [0.0; 16], band_mean: [0.0; 16], vol_mean: 0.0, primed: false, vol_smooth: 0.0, bass_avg: 0.0,
            frames_since_peak: 1000, frame_counter: 0, last_bands: [0; 16], last_volume: 0.0, last_peak: false,
            last_major_peak_hz: 0.0, last_band_db: [0.0; 16], last_vol_db: -120.0, last_silent: true,
            last_power: vec![0.0; FFT_SIZE / 2], bin_hz, beats: BeatTracker::default(), drops: DropDetector::default(),
        }
    }

    /// What the effects need from the latest frame (cheap to copy to the window's previews).
    pub fn frame(&self) -> Frame {
        Frame {
            band_db: self.last_band_db, vol_db: self.last_vol_db, silent: self.last_silent, power: self.last_power.clone(),
            bin_hz: self.bin_hz, major_peak_hz: self.last_major_peak_hz, peak: self.last_peak, bands: self.last_bands,
            bpm_confident: self.beats.confident(), bpm: self.beats.bpm, tick: self.beats.tick, beat_index: self.beats.beat_index,
            phase: self.beats.phase, drop_state: self.drops.state, drop_progress: self.drops.progress,
            drop_count: self.drops.count, drop_lifts: self.drops.lifts, drop_recent: self.drops.lift_recent(),
        }
    }

    /// Feeds one block of samples (typically 20 ms) and writes a complete packet into `out`.
    pub fn process(&mut self, samples: &[i16], t: &Tuning, out: &mut [u8; PACKET_SIZE]) {
        let count = samples.len();
        let mut sum_sq = 0.0;
        let mut zero_cross: i32 = 0;
        let mut prev: i16 = 0;
        for (i, &s) in samples.iter().enumerate() {
            sum_sq += s as f64 * s as f64;
            if i > 0 && ((prev < 0) != (s < 0)) {
                zero_cross += 1;
            }
            prev = s;
            self.ring[self.ring_pos] = s as f64 / 32768.0;
            self.ring_pos = (self.ring_pos + 1) % FFT_SIZE;
        }
        let rms = if count > 0 { (sum_sq / count as f64).sqrt() / 32768.0 } else { 0.0 };
        let vol_db = 20.0 * (rms + 1e-9).log10();
        let silent = vol_db < SILENCE_DB;

        for i in 0..FFT_SIZE {
            self.re[i] = self.ring[(self.ring_pos + i) % FFT_SIZE] * self.window[i];
            self.im[i] = 0.0;
        }
        fft(&mut self.re, &mut self.im);

        let range = t.range_db.max(10.0);
        let gate = t.gate.clamp(0.0, 200.0);
        let decay = t.decay.clamp(0.3, 0.97);
        let mut band_db = [0.0f64; 16];
        for b in 0..16 {
            let mut e = 0.0;
            let mut k = self.band_lo[b];
            while k < self.band_hi[b] && k < FFT_SIZE / 2 {
                e += self.re[k] * self.re[k] + self.im[k] * self.im[k];
                k += 1;
            }
            band_db[b] = 10.0 * (e * 4.0 / ((FFT_SIZE * FFT_SIZE) as f64 / 4.0) + 1e-14).log10();
        }
        self.last_band_db = band_db;
        self.last_vol_db = vol_db;
        self.last_silent = silent;
        for k in 0..FFT_SIZE / 2 {
            self.last_power[k] = self.re[k] * self.re[k] + self.im[k] * self.im[k];
        }
        self.beats.process(&self.last_power, self.bin_hz, silent);
        self.drops.process(&band_db, vol_db, silent, self.beats.bpm, self.beats.confidence);

        let k_min = (60.0 / self.bin_hz) as usize;
        let k_max = (FFT_SIZE / 2 - 1).min((10000.0 / self.bin_hz) as usize);
        let mut peak_k = k_min;
        let mut peak_mag = 0.0;
        for k in k_min..=k_max {
            let m = self.re[k] * self.re[k] + self.im[k] * self.im[k];
            if m > peak_mag {
                peak_mag = m;
                peak_k = k;
            }
        }

        if !silent {
            if !self.primed {
                self.band_mean = band_db;
                self.vol_mean = vol_db;
                self.primed = true;
            }
            for b in 0..16 {
                self.band_mean[b] += (band_db[b] - self.band_mean[b]) * MEAN_ALPHA;
            }
            self.vol_mean += (vol_db - self.vol_mean) * MEAN_ALPHA;
        }
        let loudest_mean = self.band_mean.iter().fold(-200.0f64, |a, &b| a.max(b));
        for b in 0..16 {
            let shape = 0.5 * (self.band_mean[b] - loudest_mean);
            let gain = if b <= 4 { t.bass_db } else if b <= 10 { t.mid_db } else { t.treble_db };
            let v = if silent { 0.0 } else { apply_gate(clamp((band_db[b] - self.band_mean[b] + range * 0.5 + shape + gain) / range * 255.0), gate) };
            self.bands[b] = if v >= self.bands[b] { v } else { self.bands[b] * decay + v * (1.0 - decay) };
            self.last_bands[b] = round(self.bands[b]) as i32;
        }

        let vol_range = range * 0.6;
        let vol_raw = if silent { 0.0 } else { apply_gate(clamp((vol_db - self.vol_mean + vol_range * 0.5) / vol_range * 255.0), gate) };
        let vol_decay = (decay + 0.05).min(0.97);
        self.vol_smooth = if vol_raw > self.vol_smooth { self.vol_smooth * 0.3 + vol_raw * 0.7 } else { self.vol_smooth * vol_decay + vol_raw * (1.0 - vol_decay) };

        let bass = (self.bands[0] + self.bands[1] + self.bands[2]) / 3.0;
        let mut peak = false;
        self.frames_since_peak += 1;
        if !silent && bass > 140.0 && bass > self.bass_avg * t.beat_ratio.max(1.05) && self.frames_since_peak > 6 {
            peak = true;
            self.frames_since_peak = 0;
        }
        self.bass_avg = self.bass_avg * 0.95 + bass * 0.05;

        let major_peak_hz = if silent { 0.0 } else { (peak_k as f64 * self.bin_hz) as f32 };
        self.last_volume = self.vol_smooth as f32;
        self.last_peak = peak;
        self.last_major_peak_hz = major_peak_hz;

        // packet
        out[..6].copy_from_slice(b"00002\0");
        let pressure = round(self.vol_smooth * 256.0) as i32;
        out[6] = (pressure >> 8) as u8;
        out[7] = pressure as u8;
        out[8..12].copy_from_slice(&(vol_raw as f32).to_le_bytes());
        out[12..16].copy_from_slice(&(self.vol_smooth as f32).to_le_bytes());
        out[16] = peak as u8;
        out[17] = self.frame_counter;
        self.frame_counter = self.frame_counter.wrapping_add(1);
        for b in 0..16 {
            out[18 + b] = self.last_bands[b] as u8;
        }
        out[34] = zero_cross as u8;
        out[35] = (zero_cross >> 8) as u8;
        out[36..40].copy_from_slice(&((self.vol_smooth * 16.0) as f32).to_le_bytes());
        out[40..44].copy_from_slice(&major_peak_hz.to_le_bytes());
    }
}

fn apply_gate(v: f64, gate: f64) -> f64 {
    if gate <= 0.0 {
        return v;
    }
    if v <= gate { 0.0 } else { (v - gate) / (255.0 - gate) * 255.0 }
}

fn clamp(v: f64) -> f64 {
    v.clamp(0.0, 255.0)
}

/// In-place iterative radix-2 FFT (the same operations, in the same order, as the Java version).
fn fft(re: &mut [f64], im: &mut [f64]) {
    let n = re.len();
    let mut j = 0usize;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let ang = -2.0 * std::f64::consts::PI / len as f64;
        let (w_re, w_im) = (ang.cos(), ang.sin());
        let mut i = 0;
        while i < n {
            let (mut c_re, mut c_im) = (1.0f64, 0.0f64);
            for k in 0..len / 2 {
                let a = i + k;
                let b = a + len / 2;
                let t_re = re[b] * c_re - im[b] * c_im;
                let t_im = re[b] * c_im + im[b] * c_re;
                re[b] = re[a] - t_re;
                im[b] = im[a] - t_im;
                re[a] += t_re;
                im[a] += t_im;
                let n_re = c_re * w_re - c_im * w_im;
                c_im = c_re * w_im + c_im * w_re;
                c_re = n_re;
            }
            i += len;
        }
        len <<= 1;
    }
}

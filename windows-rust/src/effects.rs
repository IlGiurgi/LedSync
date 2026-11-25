// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 LedSync contributors
//! Effects computed on the PC and streamed to WLED as raw pixel colours: a line-by-line port of
//! DirectEffects.java, keeping Java's float/double arithmetic so the lights look the same as on the phone.
//!
//! The LedFx-based effects are adapted from LedFx (https://github.com/LedFx/LedFx),
//! Copyright (C) the LedFx developers, licensed under the GNU GPL v3. See NOTICE.md.

use crate::analyzer::{Frame, FFT_SIZE};
use crate::jmath::{round, roundf, JRandom};
use crate::tuning::Tuning;
use std::f64::consts::PI;

/// (Italian, English) names and descriptions, in effect-number order.
pub const NAMES: [(&str, &str); 36] = [
    ("Pulsazione bassi", "Bass pulse"), ("Energy", "Energy"), ("Scroll", "Scroll"), ("Wavelength", "Wavelength"),
    ("Bands", "Bands"), ("Power", "Power"), ("Rain", "Rain"), ("Magnitude", "Magnitude"),
    ("Strobo sul battito", "Beat strobe"), ("Melt", "Melt"), ("Pitch Spectrum", "Pitch Spectrum"), ("VU meter", "VU meter"),
    ("Spettro (16 bande)", "Spectrum (16 bands)"), ("Equalizer", "Equalizer"), ("Blocks", "Blocks"), ("Blade Power", "Blade Power"),
    ("Energy 2", "Energy 2"), ("Fuoco", "Fire"), ("Lava lamp", "Lava lamp"), ("Marching", "Marching"),
    ("Water", "Water"), ("Real Strobe", "Real Strobe"), ("Bar", "Bar"), ("Scan", "Scan"),
    ("Hierarchy", "Hierarchy"), ("Crawler", "Crawler"), ("BPM Flash", "BPM Flash"), ("BPM Chase", "BPM Chase"),
    ("Fuochi d'artificio", "Fireworks"), ("Meteore", "Meteors"), ("Onde sul battito", "Beat ripples"), ("Cielo stellato", "Starry sky"),
    ("Respiro", "Breathe"), ("Battito cardiaco", "Heartbeat"), ("Caleidoscopio", "Kaleidoscope"), ("BPM Sweep", "BPM Sweep"),
];
pub const DESCRIPTIONS: [(&str, &str); 36] = [
    ("Tutta la luce batte con la cassa", "All lights hit with the kick"),
    ("Barre di bassi, medi e alti", "Bars for lows, mids and highs"),
    ("Colori che scorrono via", "Colours flowing away"),
    ("Lo spettro col gradiente", "The spectrum in your gradient"),
    ("Sei barre di frequenze", "Six frequency bars"),
    ("Gradiente, bassi e scintille", "Gradient, bass and sparks"),
    ("Gocce di colore sui colpi", "Colour drops on the hits"),
    ("Il gradiente pulsa coi bassi", "The gradient pulses with the bass"),
    ("Flash a tempo di musica", "Flashes in time with the music"),
    ("Onde liquide, rilassante", "Liquid waves, relaxing"),
    ("Il colore segue la nota", "The colour follows the note"),
    ("Livello del volume", "Volume level"),
    ("Sedici bande arcobaleno", "Sixteen rainbow bands"),
    ("Barre di frequenze col gradiente", "Frequency bars in your gradient"),
    ("Blocchi che si accendono", "Blocks lighting up"),
    ("Barra arcobaleno sui bassi", "Rainbow bar on the bass"),
    ("Onde morbide coi bassi", "Soft waves with the bass"),
    ("Fiamme che crescono coi bassi", "Flames growing with the bass"),
    ("Bolle di colore lente", "Slow colour bubbles"),
    ("Colori in marcia a tempo", "Colours marching in time"),
    ("Increspature d'acqua", "Water ripples"),
    ("Flash colorati e lampi bianchi", "Colour flashes and white sparks"),
    ("Barra che rimbalza sul battito", "A bar bouncing on the beat"),
    ("Luce che corre coi bassi", "Light running with the bass"),
    ("Colore della parte più forte", "Colour of the loudest part"),
    ("Colori che strisciano", "Crawling colours"),
    ("Flash esatti sul tempo", "Flashes locked to the tempo"),
    ("Luce che salta a ogni battito", "Light jumping on every beat"),
    ("Razzi che esplodono sui colpi", "Rockets bursting on the hits"),
    ("Comete che sfrecciano sui colpi", "Comets shooting on the hits"),
    ("Un'onda parte a ogni battito", "A wave starts on every beat"),
    ("Stelle che brillano con gli alti", "Stars twinkling with the highs"),
    ("Luce calma che segue il volume", "Calm light following the volume"),
    ("Doppio colpo, come un cuore", "Double pulse, like a heart"),
    ("Colori che girano e cambiano verso", "Colours spinning and turning around"),
    ("Luce che attraversa tutto a tempo", "Light sweeping across in time"),
];
pub const COUNT: usize = 36;

/// Effects shown first; all the others are under "Altri effetti".
pub const MAIN_EFFECTS: [usize; 6] = [0, 1, 5, 2, 17, 6];
pub const CATEGORY_NAMES: [(&str, &str); 4] =
    [("Bassi e ritmo", "Bass and rhythm"), ("Classici LedFx", "LedFx classics"), ("Frequenze", "Frequencies"), ("Atmosfera", "Ambience")];
pub const CATEGORIES: [&[usize]; 4] = [
    &[0, 26, 27, 35, 33, 15, 8, 21, 22, 7, 24],
    &[1, 2, 3, 5, 6, 10, 20],
    &[4, 13, 14, 12, 11],
    &[28, 29, 30, 34, 31, 32, 9, 16, 17, 18, 19, 25],
];

pub const PULSE: usize = 0;
pub const ENERGY: usize = 1;
pub const SCROLL: usize = 2;
pub const WAVELENGTH: usize = 3;
pub const BANDS: usize = 4;
pub const POWER: usize = 5;
pub const RAIN: usize = 6;
pub const MAGNITUDE: usize = 7;
pub const STROBE: usize = 8;
pub const MELT: usize = 9;
pub const PITCH: usize = 10;
pub const VU: usize = 11;
pub const SPECTRUM: usize = 12;
pub const EQUALIZER: usize = 13;
pub const BLOCKS: usize = 14;
pub const BLADE: usize = 15;
pub const ENERGY2: usize = 16;
pub const FIRE: usize = 17;
pub const LAVA: usize = 18;
pub const MARCHING: usize = 19;
pub const WATER: usize = 20;
pub const REAL_STROBE: usize = 21;
pub const BAR: usize = 22;
pub const SCAN: usize = 23;
pub const HIERARCHY: usize = 24;
pub const CRAWLER: usize = 25;
pub const BPM_FLASH: usize = 26;
pub const BPM_CHASE: usize = 27;
pub const FIREWORKS: usize = 28;
pub const METEOR: usize = 29;
pub const RIPPLE: usize = 30;
pub const TWINKLE: usize = 31;
pub const BREATHE: usize = 32;
pub const HEARTBEAT: usize = 33;
pub const KALEIDO: usize = 34;
pub const BPM_SWEEP: usize = 35;

/// Effects used by the automatic change: the ones that follow the music best.
pub const PARTY: [usize; 23] = [PULSE, ENERGY, POWER, SCROLL, FIRE, RAIN, ENERGY2, BLADE, EQUALIZER, BANDS, MAGNITUDE, MARCHING, BAR, SCAN,
    LAVA, BPM_FLASH, BPM_CHASE, FIREWORKS, METEOR, RIPPLE, HEARTBEAT, KALEIDO, BPM_SWEEP];

pub const GRADIENT_NAMES: [(&str, &str); 9] = [
    ("RGB classico", "Classic RGB"), ("Arcobaleno", "Rainbow"), ("Dancefloor", "Dancefloor"), ("Plasma", "Plasma"), ("Oceano", "Ocean"),
    ("Tramonto", "Sunset"), ("Fuoco", "Fire"), ("Foresta", "Forest"), ("Aurora", "Aurora"),
];
pub const GRADIENTS: [&[i32]; 9] = [
    &[0xFF0000, 0x00FF00, 0x0000FF],
    &[0xFF0000, 0xFFFF00, 0x00FF00, 0x00FFFF, 0x0000FF, 0xFF00FF],
    &[0xFF0000, 0xFF0080, 0x0000FF],
    &[0x0000FF, 0x8000FF, 0xFF0080, 0xFF8000],
    &[0x000080, 0x0060FF, 0x00FFFF],
    &[0xFF4000, 0xFF0060, 0x8000FF],
    &[0xFF0000, 0xFF6000, 0xFFD000],
    &[0x00FF40, 0xA0FF00, 0xFFFF00],
    &[0x00FF80, 0x0080FF, 0x8000FF],
];

const MEL_BINS: usize = 32;
const MEL_MIN_HZ: f64 = 40.0;
const MEL_MAX_HZ: f64 = 12000.0;
const FLOOR_DB: f64 = -65.0;
const REF_MIN_DB: f64 = -50.0;
const REF_FALL_DB: f64 = 0.04;
const BAND_CENTER_HZ: [f64; 16] = [60., 105., 170., 255., 360., 490., 680., 950., 1260., 1640., 2140., 2700., 3350., 4080., 5650., 8100.];
const RADIAL: usize = 48;
const MAX_P: usize = 160;

/// The settings the effects read (copied from the live Tuning at each call).
#[derive(Clone, Copy, Default)]
struct T {
    range_db: f64,
    bass_db: f64,
    mid_db: f64,
    treble_db: f64,
    gate: f64,
    decay: f64,
    gradient: usize,
    mirror: bool,
    blur: i32,
    roll: i32,
    additive: bool,
    scroll_speed: i32,
    beat_colors: bool,
}

impl From<&Tuning> for T {
    fn from(t: &Tuning) -> Self {
        T {
            range_db: t.range_db, bass_db: t.bass_db, mid_db: t.mid_db, treble_db: t.treble_db, gate: t.gate, decay: t.decay,
            gradient: t.gradient, mirror: t.mirror, blur: t.blur, roll: t.roll, additive: t.additive, scroll_speed: t.scroll_speed,
            beat_colors: t.beat_colors,
        }
    }
}

pub struct DirectEffects {
    t: T,
    ref_bass: f64, ref_mid: f64, ref_high: f64, ref_vol: f64, ref_mel: f64,
    ref_band: [f64; 16],
    pub bass: f64, pub mid: f64, pub high: f64, pub vol: f64,
    prev_high: f64, prev_mid: f64,
    spec: [f64; 16],
    mel: [f64; MEL_BINS],
    mel_db: [f64; MEL_BINS],
    ref_mel_bin: [f64; MEL_BINS],
    mel_lo: Vec<usize>, mel_hi: Vec<usize>,
    major_peak_hz: f64,
    beat: bool, onset: bool, silent: bool,
    beat_count: i32,

    pub rnd: JRandom,
    work: Vec<f32>, filt: Vec<f32>, scroll: Vec<f32>, sparks: Vec<f32>, bass_bar: Vec<f32>, pitch: Vec<f32>,
    drop_age: Vec<i32>, drop_color: Vec<f32>,
    rain_filt: [f64; 3],
    roll_offset: f64, strobe: f64, melt_time: f64, bass_slow: f64,
    bpm_tick: bool, bpm_sure: bool, bpm_index: i64, bpm_phase: f64, color_shift: f64, color_shift_target: f64,
    beat_cooldown: i32,
    frame: i64, last_beat_frame: i64,
    beat_interval: f64, bar_color: f64, anim_time: f64, scan_pos: f64, blade_len: f64,
    bar_phase: i32, scan_dir: i32,
    heat: Vec<f32>, blade: Vec<f32>, real_bass: Vec<f32>, real_flash: Vec<f32>,
    water_a: Vec<f64>, water_b: Vec<f64>,
    hier_color: [i32; 3], hier_power: f64,
    last_low_frame: i64, last_mid_frame: i64,

    radial: Vec<u8>, col_level: Vec<f32>, col_peak: Vec<f32>,

    p_pos: [f64; MAX_P], p_vel: [f64; MAX_P], p_life: [f64; MAX_P], p_fade: [f64; MAX_P], p_color: [i32; MAX_P], p_rocket: [bool; MAX_P],
    p_count: usize,
    trail: Vec<f32>,
    ring_pos: [f64; 8], ring_amp: [f64; 8], ring_col: [f64; 8], ring_next: usize,
    star: Vec<f32>, star_hue: Vec<f32>,
    breath_level: f64, breath_phase: f64,
    heart_a: f64, heart_b: f64, heart_delay: i32,
    kaleido_pos: f64, kaleido_dir: f64, kaleido_speed: f64,
    balance_avg: [f64; 3],
}

impl Default for DirectEffects {
    fn default() -> Self {
        Self::with_random(JRandom::from_time())
    }
}

impl DirectEffects {
    pub fn with_random(rnd: JRandom) -> Self {
        DirectEffects {
            t: T::default(),
            ref_bass: REF_MIN_DB, ref_mid: REF_MIN_DB, ref_high: REF_MIN_DB, ref_vol: REF_MIN_DB, ref_mel: REF_MIN_DB,
            ref_band: [REF_MIN_DB; 16], bass: 0.0, mid: 0.0, high: 0.0, vol: 0.0, prev_high: 0.0, prev_mid: 0.0,
            spec: [0.0; 16], mel: [0.0; MEL_BINS], mel_db: [0.0; MEL_BINS], ref_mel_bin: [REF_MIN_DB; MEL_BINS],
            mel_lo: Vec::new(), mel_hi: Vec::new(), major_peak_hz: 0.0, beat: false, onset: false, silent: true, beat_count: 0,
            rnd, work: Vec::new(), filt: Vec::new(), scroll: Vec::new(), sparks: Vec::new(), bass_bar: Vec::new(), pitch: Vec::new(),
            drop_age: Vec::new(), drop_color: Vec::new(), rain_filt: [0.0; 3], roll_offset: 0.0, strobe: 0.0, melt_time: 0.0,
            bass_slow: 0.0, bpm_tick: false, bpm_sure: false, bpm_index: 0, bpm_phase: 0.0, color_shift: 0.0, color_shift_target: 0.0,
            beat_cooldown: 0, frame: 0, last_beat_frame: 0, beat_interval: 25.0, bar_color: 0.0, anim_time: 0.0, scan_pos: 0.0,
            blade_len: 0.0, bar_phase: 0, scan_dir: 1, heat: Vec::new(), blade: Vec::new(), real_bass: Vec::new(), real_flash: Vec::new(),
            water_a: Vec::new(), water_b: Vec::new(), hier_color: [0; 3], hier_power: 0.0, last_low_frame: -1000, last_mid_frame: -1000,
            radial: vec![0; RADIAL * 3], col_level: Vec::new(), col_peak: Vec::new(),
            p_pos: [0.0; MAX_P], p_vel: [0.0; MAX_P], p_life: [0.0; MAX_P], p_fade: [0.0; MAX_P], p_color: [0; MAX_P], p_rocket: [false; MAX_P],
            p_count: 0, trail: Vec::new(), ring_pos: [0.0; 8], ring_amp: [0.0; 8], ring_col: [0.0; 8], ring_next: 0,
            star: Vec::new(), star_hue: Vec::new(), breath_level: 0.0, breath_phase: 0.0, heart_a: 0.0, heart_b: 0.0, heart_delay: -1,
            kaleido_pos: 0.0, kaleido_dir: 1.0, kaleido_speed: 0.0, balance_avg: [0.3; 3],
        }
    }

    // ================================================================== audio analysis

    /// Updates all levels from the analyser's latest frame. Call once per audio frame.
    pub fn update(&mut self, a: &Frame, tu: &Tuning) {
        self.t = T::from(tu);
        let db = &a.band_db;
        self.silent = a.silent;
        let (b_db, m_db, h_db) = (sum_db(db, 0, 3), sum_db(db, 4, 9), sum_db(db, 10, 15));
        self.ref_bass = self.track(self.ref_bass, b_db);
        self.ref_mid = self.track(self.ref_mid, m_db);
        self.ref_high = self.track(self.ref_high, h_db);
        self.ref_vol = self.track(self.ref_vol, a.vol_db);

        self.prev_high = self.high;
        self.prev_mid = self.mid;
        let silent = self.silent;
        let lb = self.level(b_db, self.ref_bass, 0.0);
        let lm = self.level(m_db, self.ref_mid, 0.0);
        let lh = self.level(h_db, self.ref_high, 0.0);
        let bv = if silent { 0.0 } else { gain(self.balance(0, lb), self.t.bass_db) };
        let mv = if silent { 0.0 } else { gain(self.balance(1, lm), self.t.mid_db) };
        let hv = if silent { 0.0 } else { gain(self.balance(2, lh), self.t.treble_db) };
        self.bass = self.smooth(self.bass, bv);
        self.mid = self.smooth(self.mid, mv);
        self.high = self.smooth(self.high, hv);
        let vv = if silent { 0.0 } else { self.level(a.vol_db, self.ref_vol, 0.0) };
        self.vol = self.smooth(self.vol, vv);
        for b in 0..16 {
            self.ref_band[b] = self.track(self.ref_band[b], db[b]);
            let v = if silent { 0.0 } else { self.level(db[b], self.ref_band[b], self.gain_for(BAND_CENTER_HZ[b])) };
            self.spec[b] = self.smooth(self.spec[b], v);
        }

        if self.mel_lo.is_empty() {
            self.build_mel(a.bin_hz, a.power.len());
        }
        let mut max_db = -200.0f64;
        for m in 0..MEL_BINS {
            let mut p = 0.0;
            for k in self.mel_lo[m]..=self.mel_hi[m] {
                p += a.power[k];
            }
            let centre = MEL_MIN_HZ * (MEL_MAX_HZ / MEL_MIN_HZ).powf((m as f64 + 0.5) / MEL_BINS as f64);
            self.mel_db[m] = 10.0 * (p * 16.0 / (FFT_SIZE as f64 * FFT_SIZE as f64) + 1e-14).log10() + 2.5 * log2(centre / 100.0);
            max_db = max_db.max(self.mel_db[m]);
        }
        self.ref_mel = self.track(self.ref_mel, max_db);
        for m in 0..MEL_BINS {
            let centre = MEL_MIN_HZ * (MEL_MAX_HZ / MEL_MIN_HZ).powf((m as f64 + 0.5) / MEL_BINS as f64);
            self.ref_mel_bin[m] = self.track(self.ref_mel_bin[m], self.mel_db[m]);
            let r = self.ref_mel_bin[m].max(self.ref_mel - 15.0);
            let v = if silent { 0.0 } else { self.level4(self.mel_db[m], r, self.gain_for(centre), 0.75) };
            self.mel[m] = self.smooth(self.mel[m], v);
        }

        self.major_peak_hz = a.major_peak_hz as f64;
        self.beat = a.peak;
        if self.beat {
            self.beat_count += 1;
            let gap = self.frame - self.last_beat_frame;
            if (15..=75).contains(&gap) {
                self.beat_interval += (gap as f64 - self.beat_interval) * 0.3;
            }
            self.last_beat_frame = self.frame;
            self.bar_phase = 1 - self.bar_phase;
            if self.bar_phase == 0 {
                self.bar_color = (self.bar_color + 0.15) % 1.0;
            }
        }
        self.onset = self.beat || (self.high - self.prev_high > 0.3) || (self.mid - self.prev_mid > 0.35);

        self.bpm_sure = a.bpm_confident && !silent;
        self.bpm_tick = self.bpm_sure && a.tick;
        self.bpm_index = a.beat_index;
        self.bpm_phase = a.phase;
        if self.beat_cooldown > 0 {
            self.beat_cooldown -= 1;
        }
        let step = if self.bpm_sure { self.bpm_tick } else { self.beat && self.beat_cooldown == 0 };
        if self.t.beat_colors && step {
            self.color_shift_target += 1.0 / 6.0;
            self.beat_cooldown = 12;
        }
        self.color_shift += (self.color_shift_target - self.color_shift) * 0.35;
        if self.color_shift_target > 1000.0 {
            self.color_shift_target -= 1000.0;
            self.color_shift -= 1000.0;
        }
    }

    fn gain_for(&self, hz: f64) -> f64 {
        if hz < 430.0 { self.t.bass_db } else if hz < 2400.0 { self.t.mid_db } else { self.t.treble_db }
    }

    fn build_mel(&mut self, bin_hz: f64, bins: usize) {
        self.mel_lo = vec![0; MEL_BINS];
        self.mel_hi = vec![0; MEL_BINS];
        for m in 0..MEL_BINS {
            let f0 = MEL_MIN_HZ * (MEL_MAX_HZ / MEL_MIN_HZ).powf(m as f64 / MEL_BINS as f64);
            let f1 = MEL_MIN_HZ * (MEL_MAX_HZ / MEL_MIN_HZ).powf((m + 1) as f64 / MEL_BINS as f64);
            let lo = round(f0 / bin_hz) as i64;
            let hi = round(f1 / bin_hz) as i64 - 1;
            let lo = 1.max((bins as i64 - 1).min(lo));
            let hi = lo.max((bins as i64 - 1).min(hi));
            self.mel_lo[m] = lo as usize;
            self.mel_hi[m] = hi as usize;
        }
    }

    fn mel_at(&self, x: f64) -> f64 {
        let f = 0.0f64.max(((MEL_BINS - 1) as f64).min(x * (MEL_BINS - 1) as f64));
        let i = f as usize;
        let t = f - i as f64;
        if i + 1 < MEL_BINS { self.mel[i] * (1.0 - t) + self.mel[i + 1] * t } else { self.mel[i] }
    }

    // ================================================================== rendering

    pub fn mirrors(effect: usize, mirror: bool) -> bool {
        mirror && !matches!(effect, PULSE | STROBE | SPECTRUM | HIERARCHY | EQUALIZER | BLOCKS | HEARTBEAT | BREATHE | KALEIDO)
    }

    /// Renders on a grid of w columns, row by row from the top left. Equalizer and Bands become vertical
    /// bars; every other effect is drawn as rings from the centre. LEDs after the last full row get the centre colour.
    pub fn render_matrix(&mut self, effect: usize, n: usize, w: usize, hue: f64, tu: &Tuning, out: &mut [u8]) {
        self.t = T::from(tu);
        let h = 1.max(n / w);
        out[..n * 3].fill(0);
        if effect == EQUALIZER || effect == BANDS {
            self.frame += 1;
            self.roll_offset = (self.roll_offset + self.t.roll as f64 * 0.002) % 1.0;
            if self.col_level.len() != w {
                self.col_level = vec![0.0; w];
                self.col_peak = vec![0.0; w];
            }
            for c in 0..w {
                let from = c * MEL_BINS / w;
                let to = (from + 1).max((c + 1) * MEL_BINS / w);
                let mut sum = 0.0;
                for m in from..to {
                    sum += self.mel[m];
                }
                let v = 1.0f64.min(1.6 * sum / (to - from) as f64) as f32;
                self.col_level[c] = v.max(self.col_level[c] * 0.82);
                let height = self.col_level[c] * h as f32;
                self.col_peak[c] = height.max(self.col_peak[c] - 0.12);
                let col = self.gradient(if w == 1 { 0.0 } else { c as f64 / (w - 1) as f64 });
                for r in 0..h {
                    let from_bottom = h - 1 - r;
                    let lit = 0.0f32.max(1.0f32.min(height - from_bottom as f32));
                    let i = (r * w + c) * 3;
                    if lit > 0.0 {
                        out[i] = to_byte(col[0] as f32 * lit);
                        out[i + 1] = to_byte(col[1] as f32 * lit);
                        out[i + 2] = to_byte(col[2] as f32 * lit);
                    } else if self.col_peak[c] > 0.5 && from_bottom as i64 == ((h - 1) as i64).min(self.col_peak[c] as i64) {
                        out[i] = to_byte(col[0] as f32 * 0.5);
                        out[i + 1] = to_byte(col[1] as f32 * 0.5);
                        out[i + 2] = to_byte(col[2] as f32 * 0.5);
                    }
                }
            }
            let dot = self.gradient(0.0);
            let b = self.bass as f32;
            for i in w * h..n {
                out[i * 3] = to_byte(dot[0] as f32 * b);
                out[i * 3 + 1] = to_byte(dot[1] as f32 * b);
                out[i * 3 + 2] = to_byte(dot[2] as f32 * b);
            }
            return;
        }
        let mut radial = std::mem::take(&mut self.radial);
        self.render(effect, RADIAL, hue, tu, &mut radial);
        let centre = Self::mirrors(effect, self.t.mirror);
        let cx = (w as f64 - 1.0) / 2.0;
        let cy = (h as f64 - 1.0) / 2.0;
        let max_d = cx.hypot(cy);
        for r in 0..h {
            for c in 0..w {
                let d = if max_d == 0.0 { 0.0 } else { (c as f64 - cx).hypot(r as f64 - cy) / max_d };
                let src = if centre { RADIAL / 2 + round(d * (RADIAL / 2 - 1) as f64) as usize } else { round(d * (RADIAL - 1) as f64) as usize };
                let i = (r * w + c) * 3;
                out[i..i + 3].copy_from_slice(&radial[src * 3..src * 3 + 3]);
            }
        }
        let mid = (if centre { RADIAL / 2 } else { 0 }) * 3;
        for i in w * h..n {
            out[i * 3..i * 3 + 3].copy_from_slice(&radial[mid..mid + 3]);
        }
        self.radial = radial;
    }

    /// Renders `n` pixels as RGB bytes into `out` (length >= 3n).
    pub fn render(&mut self, effect: usize, n: usize, hue: f64, tu: &Tuning, out: &mut [u8]) {
        self.t = T::from(tu);
        let mirror = Self::mirrors(effect, self.t.mirror);
        self.frame += 1;
        let len = if mirror { (n + 1) / 2 } else { n };
        if self.work.len() != len * 3 {
            self.work = vec![0.0; len * 3];
        }
        self.work.fill(0.0);
        self.roll_offset = (self.roll_offset + self.t.roll as f64 * 0.002) % 1.0;

        match effect {
            ENERGY => self.energy(len),
            SCROLL => self.scroll(len),
            WAVELENGTH => self.wavelength(len),
            BANDS => self.bands(len),
            POWER => self.power(len),
            RAIN => self.rain(len),
            MAGNITUDE => self.magnitude(len),
            STROBE => self.strobe(len),
            MELT => self.melt(len),
            PITCH => self.pitch(len),
            VU => self.vu(len),
            SPECTRUM => self.spectrum(len),
            EQUALIZER => self.equalizer(len),
            BLOCKS => self.blocks(len),
            BLADE => self.blade(len),
            ENERGY2 => self.energy2(len),
            FIRE => self.fire(len),
            LAVA => self.lava(len),
            MARCHING => self.marching(len),
            WATER => self.water(len),
            REAL_STROBE => self.real_strobe(len),
            BAR => self.bar(len),
            SCAN => self.scan(len),
            HIERARCHY => self.hierarchy(len),
            CRAWLER => self.crawler(len),
            BPM_FLASH => self.bpm_flash(len),
            BPM_CHASE => self.bpm_chase(len),
            FIREWORKS => self.fireworks(len),
            METEOR => self.meteor(len),
            RIPPLE => self.ripple(len),
            TWINKLE => self.twinkle(len),
            BREATHE => self.breathe(len),
            HEARTBEAT => self.heartbeat(len),
            KALEIDO => self.kaleido(len),
            BPM_SWEEP => self.bpm_sweep(len),
            _ => self.pulse(len, hue),
        }

        if self.t.blur > 0 && !matches!(effect, PULSE | STROBE | HIERARCHY | REAL_STROBE | HEARTBEAT | BREATHE) {
            blur(&mut self.work, len, self.t.blur as i64);
        }

        for i in 0..n {
            let src = if mirror {
                (i as i64 - (n / 2) as i64).abs() - if n % 2 == 0 && i < n / 2 { 1 } else { 0 }
            } else {
                i as i64
            };
            let src = 0.max((len as i64 - 1).min(src)) as usize;
            out[i * 3] = to_byte(self.work[src * 3]);
            out[i * 3 + 1] = to_byte(self.work[src * 3 + 1]);
            out[i * 3 + 2] = to_byte(self.work[src * 3 + 2]);
        }
    }

    // ---------------------------------------------------------------- effects

    fn pulse(&mut self, len: usize, hue: f64) {
        let c = hsv(hue + self.color_shift * 360.0, 1.0, self.bass);
        for i in 0..len {
            set(&mut self.work, i, c[0] as f32, c[1] as f32, c[2] as f32);
        }
    }

    fn energy(&mut self, len: usize) {
        let lo = round(len as f64 * self.bass) as i64;
        let mi = round(len as f64 * self.mid) as i64;
        let hi = round(len as f64 * self.high) as i64;
        let (cl, cm, ch) = (self.gradient(0.0), self.gradient(0.5), self.gradient(0.999));
        for i in 0..len as i64 {
            let (mut r, mut g, mut b) = (0f32, 0f32, 0f32);
            if self.t.additive {
                if i < lo { r += cl[0] as f32; g += cl[1] as f32; b += cl[2] as f32; }
                if i < mi { r += cm[0] as f32; g += cm[1] as f32; b += cm[2] as f32; }
                if i < hi { r += ch[0] as f32; g += ch[1] as f32; b += ch[2] as f32; }
            } else {
                if i < lo { r = cl[0] as f32; g = cl[1] as f32; b = cl[2] as f32; }
                if i < mi { r = cm[0] as f32; g = cm[1] as f32; b = cm[2] as f32; }
                if i < hi { r = ch[0] as f32; g = ch[1] as f32; b = ch[2] as f32; }
            }
            set(&mut self.work, i as usize, r, g, b);
        }
        self.pixel_filter(len, 0.6, 0.35);
    }

    fn scroll(&mut self, len: usize) {
        if self.scroll.len() != len * 3 {
            self.scroll = vec![0.0; len * 3];
        }
        let speed = 1.max(roundf((self.t.scroll_speed * len as i32) as f32 / 150.0)) as usize;
        if speed <= len {
            self.scroll.copy_within(0..(len - speed) * 3, speed * 3);
        }
        for v in self.scroll.iter_mut() {
            *v *= 0.97;
        }
        let (cl, cm, ch) = (self.gradient(0.0), self.gradient(0.5), self.gradient(0.999));
        let r = (cl[0] as f64 * self.bass + cm[0] as f64 * self.mid + ch[0] as f64 * self.high) as f32;
        let g = (cl[1] as f64 * self.bass + cm[1] as f64 * self.mid + ch[1] as f64 * self.high) as f32;
        let b = (cl[2] as f64 * self.bass + cm[2] as f64 * self.mid + ch[2] as f64 * self.high) as f32;
        for i in 0..speed.min(len) {
            set(&mut self.scroll, i, r, g, b);
        }
        self.work[..len * 3].copy_from_slice(&self.scroll[..len * 3]);
    }

    fn wavelength(&mut self, len: usize) {
        for i in 0..len {
            let x = pos(i, len);
            let c = self.gradient(x);
            let v = self.mel_at(x);
            self.set_scaled(i, c, v);
        }
    }

    fn bands(&mut self, len: usize) {
        let count = 6.min(len);
        for bnd in 0..count {
            let start = bnd * len / count;
            let end = (bnd + 1) * len / count;
            let mut peak = 0.0f64;
            for m in bnd * MEL_BINS / count..(bnd + 1) * MEL_BINS / count {
                peak = peak.max(self.mel[m]);
            }
            let lit = round(peak * (end - start) as f64) as usize;
            let c = self.gradient(bnd as f64 / count as f64);
            for i in start..(start + lit).min(end) {
                set(&mut self.work, i, c[0] as f32, c[1] as f32, c[2] as f32);
            }
        }
    }

    fn power(&mut self, len: usize) {
        if self.sparks.len() != len * 3 {
            self.sparks = vec![0.0; len * 3];
            self.bass_bar = vec![0.0; len * 3];
        }
        for i in 0..self.sparks.len() {
            self.sparks[i] *= 0.85;
            self.bass_bar[i] *= 0.95;
        }
        if self.onset {
            for _ in 0..1.max(len / 20) {
                let at = self.rnd.next_int(len as i32) as usize;
                set(&mut self.sparks, at, 255.0, 255.0, 255.0);
            }
        }
        self.bass_slow = if self.bass > self.bass_slow {
            self.bass_slow + (self.bass - self.bass_slow) * 0.8
        } else {
            self.bass_slow + (self.bass - self.bass_slow) * 0.1
        };
        let idx = (self.bass_slow * len as f64) as usize;
        let bc = self.gradient(self.bass_slow);
        for i in 0..idx {
            set(&mut self.bass_bar, i, bc[0] as f32, bc[1] as f32, bc[2] as f32);
        }
        for i in 0..len {
            let x = pos(i, len);
            let c = self.gradient(x);
            let v = self.mel_at(x);
            for ch in 0..3 {
                self.work[i * 3 + ch] = (c[ch] as f64 * v) as f32 + self.bass_bar[i * 3 + ch] + self.sparks[i * 3 + ch];
            }
        }
    }

    fn rain(&mut self, len: usize) {
        if self.drop_age.len() != len {
            self.drop_age = vec![0; len];
            self.drop_color = vec![0.0; len * 3];
        }
        let input = [self.bass, self.mid, self.high];
        let sens = [0.25, 0.15, 0.15];
        let col = [self.gradient(0.0), self.gradient(0.5), self.gradient(0.999)];
        for k in 0..3 {
            if input[k] - self.rain_filt[k] > sens[k] {
                let at = self.rnd.next_int(len as i32) as usize;
                self.drop_age[at] = 1;
                set(&mut self.drop_color, at, col[k][0] as f32, col[k][1] as f32, col[k][2] as f32);
            }
            let alpha = if input[k] > self.rain_filt[k] { 0.99 } else { 0.5 };
            self.rain_filt[k] += (input[k] - self.rain_filt[k]) * alpha;
        }
        const FRAMES: i32 = 24;
        for at in 0..len {
            let age = self.drop_age[at];
            if age == 0 {
                continue;
            }
            let radius = age as f64 * 0.8f64.max(len as f64 / 120.0);
            let fade = 1.0 - age as f64 / FRAMES as f64;
            let reach = (radius + 3.0).ceil() as i64;
            for d in -reach..=reach {
                let i = at as i64 + d;
                if i < 0 || i >= len as i64 {
                    continue;
                }
                let i = i as usize;
                let v = 0.0f64.max(1.0 - ((d.abs() as f64) - radius).abs() / 2.5) * fade;
                for ch in 0..3 {
                    self.work[i * 3 + ch] += (self.drop_color[at * 3 + ch] as f64 * v) as f32;
                }
            }
            self.drop_age[at] = if age + 1 >= FRAMES { 0 } else { age + 1 };
        }
    }

    fn magnitude(&mut self, len: usize) {
        for i in 0..len {
            let c = self.gradient(pos(i, len));
            self.set_scaled(i, c, self.bass);
        }
    }

    fn strobe(&mut self, len: usize) {
        if self.beat {
            self.strobe = 1.0;
        } else {
            self.strobe *= 0.7;
        }
        if self.silent {
            self.strobe = 0.0;
        }
        let c = self.gradient((self.beat_count % 8) as f64 / 8.0);
        let v = self.strobe * self.strobe;
        for i in 0..len {
            self.set_scaled(i, c, v);
        }
    }

    fn melt(&mut self, len: usize) {
        self.melt_time += 0.02 + self.bass * 0.08;
        let t1 = frac(self.melt_time / 5.0);
        let t2 = frac(self.melt_time / 6.5);
        for i in 0..len {
            let x = 1.0 - pos(i, len);
            let mut v = sin01(x);
            v = sin01(v + t1);
            v = sin01(v + t1);
            v = v * v;
            v *= self.vol.max(self.bass).sqrt();
            let c = hsv((x + t2) * 360.0, 1.0, v);
            set(&mut self.work, i, c[0] as f32, c[1] as f32, c[2] as f32);
        }
    }

    fn pitch(&mut self, len: usize) {
        if self.pitch.len() != len * 3 {
            self.pitch = vec![0.0; len * 3];
        }
        let mut note = [0, 0, 0];
        if self.major_peak_hz > 60.0 {
            let x = 0.0f64.max(1.0f64.min(log2(self.major_peak_hz / 80.0) / log2(2000.0 / 80.0)));
            note = self.gradient(x);
        }
        for i in 0..len {
            let m = self.mel_at(pos(i, len));
            for ch in 0..3 {
                let v = (self.pitch[i * 3 + ch] as f64 * (1.0 - m) + note[ch] as f64 * m) as f32;
                self.pitch[i * 3 + ch] = v * 0.9;
            }
        }
        self.work[..len * 3].copy_from_slice(&self.pitch[..len * 3]);
    }

    fn vu(&mut self, len: usize) {
        let lit = round(self.vol * len as f64).max(0) as usize;
        for i in 0..lit.min(len) {
            let d = pos(i, len);
            set(&mut self.work, i, 255.0f64.min(510.0 * d) as f32, 255.0f64.min(510.0 * (1.0 - d)) as f32, 0.0);
        }
    }

    fn spectrum(&mut self, len: usize) {
        for i in 0..len {
            let b = 15.min(i * 16 / 1.max(len));
            let c = hsv(b as f64 * 300.0 / 16.0, 1.0, self.spec[b]);
            set(&mut self.work, i, c[0] as f32, c[1] as f32, c[2] as f32);
        }
    }

    fn presence(&self) -> f64 {
        self.vol.max(self.bass).sqrt()
    }

    fn equalizer(&mut self, len: usize) {
        let segs = 8.min(len);
        for sgm in 0..segs {
            let start = sgm * len / segs;
            let end = (sgm + 1) * len / segs;
            let mut sum = 0.0;
            let mut cnt = 0;
            for m in sgm * MEL_BINS / segs..(sgm + 1) * MEL_BINS / segs {
                sum += self.mel[m];
                cnt += 1;
            }
            let v = if cnt > 0 { 1.0f64.min(1.6 * sum / cnt as f64) } else { 0.0 };
            let lit = round(v * (end - start) as f64) as usize;
            for i in start..(start + lit).min(end) {
                let c = self.gradient(pos(i, len));
                set(&mut self.work, i, c[0] as f32, c[1] as f32, c[2] as f32);
            }
        }
    }

    fn blocks(&mut self, len: usize) {
        let count = 6.min(len);
        for bl in 0..count {
            let start = bl * len / count;
            let end = (bl + 1) * len / count;
            let mut peak = 0.0f64;
            for m in bl * MEL_BINS / count..(bl + 1) * MEL_BINS / count {
                peak = peak.max(self.mel[m]);
            }
            let c = self.gradient(bl as f64 / count as f64);
            for i in start..end {
                self.set_scaled(i, c, peak);
            }
        }
    }

    fn blade(&mut self, len: usize) {
        if self.blade.len() != len {
            self.blade = vec![0.0; len];
        }
        self.blade_len = 1.0f64.min(self.bass * 1.2);
        let idx = (self.blade_len * len as f64) as usize;
        for i in 0..len {
            self.blade[i] *= 0.82;
            if i < idx {
                self.blade[i] = 1.0;
            }
            let c = hsv(pos(i, len) * 360.0, 1.0, self.blade[i] as f64);
            set(&mut self.work, i, c[0] as f32, c[1] as f32, c[2] as f32);
        }
    }

    fn energy2(&mut self, len: usize) {
        self.anim_time += 0.01;
        let t1 = frac(self.anim_time);
        let p = self.presence();
        for i in 0..len {
            let mut v = frac(pos(i, len) + 2.0 * sin01(t1 + 0.6 * self.bass));
            v = 1.0 - (2.0 * v - 1.0).abs();
            v = v * v;
            let white = v >= 0.9 - 0.9 * self.bass;
            let c = hsv((self.bass * 0.5 + t1) * 360.0, if white { 0.0 } else { 1.0 }, v * p);
            set(&mut self.work, i, c[0] as f32, c[1] as f32, c[2] as f32);
        }
    }

    fn fire(&mut self, len: usize) {
        if self.heat.len() != len {
            self.heat = vec![0.0; len];
        }
        let cooling = (0.90 + self.bass * 0.08) as f32;
        for h in self.heat.iter_mut() {
            *h *= cooling;
        }
        let mut i = len as i64 - 1;
        while i >= 3 {
            let u = i as usize;
            self.heat[u] = (self.heat[u - 1] + self.heat[u - 2] * 2.0 + self.heat[u - 3]) / 4.0;
            i -= 1;
        }
        let sparks = 2 + (self.bass * 6.0) as i32;
        for _ in 0..sparks {
            let at = self.rnd.next_int(1.max((len as i32).min(5 + len as i32 / 10))) as usize;
            let add = (0.4 + self.bass * 1.5 * self.rnd.next_double()) as f32;
            self.heat[at] = 1.5f32.min(self.heat[at] + add);
        }
        let p = self.presence();
        for i in 0..len {
            let hv = self.heat[i];
            let h = 1.0f32.min(hv * hv) as f64 * 0.1;
            let sat = 0.0f32.max(1.0f32.min(1.0 - (hv - 1.0) * 2.0)) as f64;
            let v = 1.0f32.min(hv * 2.0) as f64 * p;
            let c = hsv(h * 360.0, sat, v);
            set(&mut self.work, i, c[0] as f32, c[1] as f32, c[2] as f32);
        }
    }

    fn lava(&mut self, len: usize) {
        self.anim_time += 0.004 * (1.0 + self.bass);
        let t1 = frac(self.anim_time);
        let t2 = frac(self.anim_time * 2.0);
        let p = self.presence();
        let bass = self.bass;
        for i in 0..len {
            let x = pos(i, len);
            let w1 = sin01(t1 + x);
            let w2 = sin01(t2 - x);
            let w3 = sin01(frac(x + w1 + w2));
            let h = t1 + x + (w1 + 0.1) * (w2 + bass * 0.7) * (w3 + bass * 0.9) * 0.1;
            let mut v = (w1 + 0.1) * (w2 + bass * 0.7) * (w3 + bass * 0.9) + 0.3;
            v = 1.0f64.min(v * v);
            let c = hsv(h * 360.0, 1.0, v * p);
            set(&mut self.work, i, c[0] as f32, c[1] as f32, c[2] as f32);
        }
    }

    fn marching(&mut self, len: usize) {
        self.anim_time += 0.003 + self.bass * 0.02;
        let t1 = frac(self.anim_time * 20.0);
        let t2 = self.anim_time;
        let p = self.presence();
        for i in 0..len {
            let x = pos(i, len);
            let w1 = sin01(t1 + x);
            let h = sin01(sin01(w1 - x));
            let w2 = sin01(t2 + 2.0 - x * 10.0);
            let v = 0.0f64.max(w1 - w2);
            let c = hsv(h * 360.0, 1.0, 1.0f64.min(v) * p);
            set(&mut self.work, i, c[0] as f32, c[1] as f32, c[2] as f32);
        }
    }

    fn water(&mut self, len: usize) {
        if self.water_a.len() != len {
            self.water_a = vec![0.0; len];
            self.water_b = vec![0.0; len];
        }
        if len < 5 {
            return;
        }
        let (bass, mid, high, frame) = (self.bass, self.mid, self.high, self.frame as f64);
        self.drop(1, bass * 1.5);
        self.drop((len / 2) as i64, bass * 1.5);
        self.drop(len as i64 - 2, bass * 1.5);
        self.drop((len as f64 * frac(0.25 + frame * 0.0004)) as i64, mid);
        self.drop((len as f64 * frac(0.75 - frame * 0.0004)) as i64, mid);
        for k in 0..4 {
            let dir = if k % 2 == 0 { 1.0 } else { -1.0 };
            self.drop((len as f64 * frac(0.125 + k as f64 * 0.25 + frame * 0.0007 * dir)) as i64, high * 0.7);
        }
        for _ in 0..2 {
            for i in 1..len - 1 {
                let v = (self.water_a[i - 1] + self.water_a[i + 1]) - self.water_b[i];
                self.water_b[i] = v - v / 16.0;
            }
            std::mem::swap(&mut self.water_a, &mut self.water_b);
        }
        for i in 0..len {
            let h = self.water_a[i];
            let v = 1.0f64.min(h.abs() * 2.0);
            let c = self.gradient(0.0f64.max(0.999f64.min(0.5 + h * 0.5)));
            self.set_scaled(i, c, v);
        }
    }

    fn drop(&mut self, at: i64, height: f64) {
        if height <= 0.02 || at < 1 || at >= self.water_a.len() as i64 - 1 {
            return;
        }
        let a = at as usize;
        self.water_a[a] = (-1.5f64).max(1.5f64.min(self.water_a[a] + height * 0.4));
    }

    fn real_strobe(&mut self, len: usize) {
        if self.real_bass.len() != len * 3 {
            self.real_bass = vec![0.0; len * 3];
            self.real_flash = vec![0.0; len * 3];
        }
        for i in 0..self.real_bass.len() {
            self.real_bass[i] *= 0.82;
            self.real_flash[i] *= 0.6;
        }
        if self.beat {
            let c = self.gradient((self.beat_count % 10) as f64 / 10.0);
            for i in 0..len {
                set(&mut self.real_bass, i, c[0] as f32, c[1] as f32, c[2] as f32);
            }
        }
        if self.onset && !self.beat {
            let w = 1.max(len.min(len / 6));
            let at = if len > w { self.rnd.next_int((len - w) as i32) as usize } else { 0 };
            for i in at..at + w {
                set(&mut self.real_flash, i, 255.0, 255.0, 255.0);
            }
        }
        for i in 0..len * 3 {
            self.work[i] = self.real_bass[i] + self.real_flash[i];
        }
    }

    fn bar(&mut self, len: usize) {
        let osc = 1.0f64.min((self.frame - self.last_beat_frame) as f64 / 10.0f64.max(self.beat_interval));
        let mut x = 0.5 * (PI * (osc - 0.5)).sin() + 0.5;
        let bar_len = 0.3;
        x *= 1.0 - bar_len;
        let start = if self.bar_phase == 0 { x } else { 1.0 - (x + bar_len) };
        let end = start + bar_len;
        let c = self.gradient(self.bar_color);
        let mut v = 1.0f64.min(0.25 + self.presence());
        if self.silent {
            v = 0.0;
        }
        let from = (start * len as f64) as i64;
        let to = (len as i64).min((end * len as f64).ceil() as i64);
        for i in from.max(0)..to {
            self.set_scaled(i as usize, c, v);
        }
    }

    fn scan(&mut self, len: usize) {
        let width = 1.max(len / 6);
        self.scan_pos += self.scan_dir as f64 * (0.2 + self.bass * 3.0) * len as f64 / 150.0;
        if self.scan_pos > (len - width) as f64 {
            self.scan_pos = (len - width) as f64;
            self.scan_dir = -1;
        }
        if self.scan_pos < 0.0 {
            self.scan_pos = 0.0;
            self.scan_dir = 1;
        }
        let c = self.gradient(self.scan_pos / 1.max(len as i64 - width as i64) as f64);
        let v = if self.silent { 0.0 } else { 1.0f64.min(0.3 * self.presence() + self.bass) };
        let from = self.scan_pos as usize;
        for i in from..len.min(from + width) {
            self.set_scaled(i, c, v);
        }
    }

    fn hierarchy(&mut self, len: usize) {
        let (cl, cm, ch) = (self.gradient(0.0), self.gradient(0.5), self.gradient(0.999));
        if self.bass > 0.35 {
            self.hier_color = cl;
            self.hier_power = self.bass;
            self.last_low_frame = self.frame;
        } else if self.frame - self.last_low_frame > 15 {
            if self.mid > 0.3 {
                self.hier_color = cm;
                self.hier_power = self.mid;
                self.last_mid_frame = self.frame;
            } else if self.frame - self.last_mid_frame > 15 {
                self.hier_color = ch;
                self.hier_power = self.high;
            }
        }
        let v = if self.silent { 0.0 } else { 1.0f64.min(self.hier_power.powf(0.6)) };
        let c = self.hier_color;
        for i in 0..len {
            self.set_scaled(i, c, v);
        }
    }

    fn crawler(&mut self, len: usize) {
        self.anim_time += 0.004 + self.bass * 0.03;
        let t1 = frac(self.anim_time * 0.7);
        let t2 = frac(self.anim_time * 1.3);
        let t3 = frac(self.anim_time * 1.3 + self.bass * 0.2);
        let p = self.presence();
        for i in 0..len {
            let mut h = (i as f64 + t3 * len as f64) / len as f64 * 1.5;
            h = (h % 0.15) + pos(i, len) + (2.0 * PI * t1).sin();
            let mut v = sin01(h + t2);
            v = v * v;
            let c = hsv(h * 360.0, 1.0, v * p);
            set(&mut self.work, i, c[0] as f32, c[1] as f32, c[2] as f32);
        }
    }

    fn pixel_filter(&mut self, len: usize, rise: f32, fall: f32) {
        if self.filt.len() != len * 3 {
            self.filt = vec![0.0; len * 3];
        }
        for i in 0..len * 3 {
            let a = if self.work[i] > self.filt[i] { rise } else { fall };
            self.filt[i] += (self.work[i] - self.filt[i]) * a;
            self.work[i] = self.filt[i];
        }
    }

    fn beat_phase(&self) -> (f64, i64) {
        let ph = if self.bpm_sure {
            self.bpm_phase
        } else {
            1.0f64.min((self.frame - self.last_beat_frame) as f64 / 10.0f64.max(self.beat_interval))
        };
        (ph, if self.bpm_sure { self.bpm_index } else { self.beat_count as i64 })
    }

    fn bpm_flash(&mut self, len: usize) {
        let (ph, idx) = self.beat_phase();
        let down = idx % 4 == 0;
        let v = (1.0 - ph).powf(1.6) * (if down { 1.0 } else { 0.75 }) * 1.0f64.min(self.presence() * 3.0);
        let c = self.gradient((idx % 8) as f64 / 8.0);
        let wr: f32 = if down { (0.35 * (1.0 - ph)) as f32 } else { 0.0 };
        for i in 0..len {
            let r = ((c[0] as f32 + (255 - c[0]) as f32 * wr) as f64 * v) as f32;
            let g = ((c[1] as f32 + (255 - c[1]) as f32 * wr) as f64 * v) as f32;
            let b = ((c[2] as f32 + (255 - c[2]) as f32 * wr) as f64 * v) as f32;
            set(&mut self.work, i, r, g, b);
        }
    }

    fn bpm_chase(&mut self, len: usize) {
        let (ph, idx) = self.beat_phase();
        let seg = (idx % 4) as usize;
        let prev = (seg + 3) % 4;
        let pres = 1.0f64.min(self.presence() * 3.0);
        let c = self.gradient(((idx / 4) % 6) as f64 / 6.0);
        for i in 0..len {
            let sgm = 3.min(i * 4 / 1.max(len));
            let mut v = if sgm == seg { 1.0 - 0.6 * ph } else if sgm == prev { 0.4 * (1.0 - ph) } else { 0.0 };
            v *= pres;
            self.set_scaled(i, c, v);
        }
    }

    // ---------------------------------------------------------------- LedSync effects

    fn spawn(&mut self, pos: f64, vel: f64, rgb: i32, fade: f64, rocket: bool) {
        if self.p_count >= MAX_P {
            return;
        }
        let k = self.p_count;
        self.p_pos[k] = pos;
        self.p_vel[k] = vel;
        self.p_color[k] = rgb;
        self.p_life[k] = 1.0;
        self.p_fade[k] = fade;
        self.p_rocket[k] = rocket;
        self.p_count += 1;
    }

    fn step_particles(&mut self, gravity: f64) {
        let born = self.p_count;
        for k in 0..born {
            self.p_pos[k] += self.p_vel[k];
            self.p_vel[k] = self.p_vel[k] * 0.97 - gravity;
            self.p_life[k] -= self.p_fade[k];
            if self.p_rocket[k] && (self.p_vel[k] <= 0.002 || self.p_life[k] <= 0.0) {
                let n = 10 + self.rnd.next_int(10);
                let hue = self.rnd.next_double();
                let mut s = 0;
                while s < n && self.p_count < MAX_P {
                    let r = self.rnd.next_double();
                    let c = self.gradient(hue + r * 0.15);
                    let v = (self.rnd.next_double() - 0.5) * 0.03;
                    let fade = 0.02 + self.rnd.next_double() * 0.02;
                    self.spawn(self.p_pos[k], v, pack(c), fade, false);
                    s += 1;
                }
                self.p_life[k] = 0.0;
            }
        }
        let mut alive = 0;
        for k in 0..self.p_count {
            if self.p_life[k] > 0.0 && self.p_pos[k] > -0.05 && self.p_pos[k] < 1.05 {
                self.copy_particle(k, alive);
                alive += 1;
            }
        }
        self.p_count = alive;
    }

    fn copy_particle(&mut self, from: usize, to: usize) {
        self.p_pos[to] = self.p_pos[from];
        self.p_vel[to] = self.p_vel[from];
        self.p_life[to] = self.p_life[from];
        self.p_fade[to] = self.p_fade[from];
        self.p_color[to] = self.p_color[from];
        self.p_rocket[to] = self.p_rocket[from];
    }

    fn fireworks(&mut self, len: usize) {
        if self.trail.len() != len * 3 {
            self.trail = vec![0.0; len * 3];
        }
        if self.beat && !self.silent {
            let height = 0.35 + 0.6 * self.bass.max(self.rnd.next_double() * 0.6);
            self.spawn(0.0, 0.02 + 0.03 * height, 0xFFE0B0, 0.01, true);
        }
        if self.onset && !self.beat && !self.silent && self.high > 0.5 && self.rnd.next_double() < 0.3 {
            let p = 0.3 + self.rnd.next_double() * 0.6;
            self.spawn(p, 0.0, 0xFFFFFF, 0.08, false);
        }
        self.step_particles(0.0006);
        for v in self.trail.iter_mut() {
            *v *= 0.82;
        }
        for k in 0..self.p_count {
            let v = if self.p_rocket[k] { 0.8 } else { self.p_life[k] * self.p_life[k] };
            dot(&mut self.trail, len, self.p_pos[k], self.p_color[k], v);
        }
        self.work[..len * 3].copy_from_slice(&self.trail[..len * 3]);
    }

    fn meteor(&mut self, len: usize) {
        if self.trail.len() != len * 3 {
            self.trail = vec![0.0; len * 3];
        }
        if self.onset && !self.silent && self.p_count < 12 {
            let x = if self.beat { (self.beat_count % 6) as f64 / 6.0 } else { 0.5 + self.rnd.next_double() * 0.5 };
            let c = self.gradient(x);
            self.spawn(0.0, 0.008 + 0.025 * self.bass.max(self.vol), pack(c), 0.004, false);
        }
        let mut alive = 0;
        for k in 0..self.p_count {
            self.p_pos[k] += self.p_vel[k];
            self.p_life[k] -= self.p_fade[k];
            if self.p_pos[k] < 1.05 && self.p_life[k] > 0.0 {
                self.copy_particle(k, alive);
                self.p_rocket[alive] = false;
                alive += 1;
            }
        }
        self.p_count = alive;
        let decay = (0.80 + 0.12 * (1.0 - self.bass)) as f32;
        for v in self.trail.iter_mut() {
            *v *= decay;
        }
        for k in 0..self.p_count {
            dot(&mut self.trail, len, self.p_pos[k], self.p_color[k], 1.0);
            if self.rnd.next_double() < 0.15 {
                let p = 0.0f64.max(self.p_pos[k] - self.rnd.next_double() * 0.1);
                dot(&mut self.trail, len, p, 0xFFFFFF, 0.3);
            }
        }
        self.work[..len * 3].copy_from_slice(&self.trail[..len * 3]);
    }

    fn ripple(&mut self, len: usize) {
        let step = if self.bpm_sure { self.bpm_tick } else { self.beat };
        if step && !self.silent {
            let r = self.ring_next;
            self.ring_pos[r] = 0.0;
            self.ring_amp[r] = 0.7 + 0.3 * self.bass;
            self.ring_col[r] = ((if self.bpm_sure { self.bpm_index } else { self.beat_count as i64 }) % 6) as f64 / 6.0;
            self.ring_next = (r + 1) % self.ring_pos.len();
        }
        let speed = if self.bpm_sure && self.beat_interval > 0.0 { 1.0 / 15.0f64.max(self.beat_interval * 1.6) } else { 0.025 };
        let width = 0.07 + 0.08 * self.mid;
        let base = 0.08 * self.presence();
        let bg = self.gradient(0.75);
        for i in 0..len {
            self.set_scaled(i, bg, base);
        }
        for r in 0..self.ring_pos.len() {
            if self.ring_amp[r] <= 0.01 {
                continue;
            }
            let c = self.gradient(self.ring_col[r]);
            for i in 0..len {
                let d = (pos(i, len) - self.ring_pos[r]).abs() / width;
                if d >= 1.0 {
                    continue;
                }
                let v = self.ring_amp[r] * (1.0 - d * d);
                for ch in 0..3 {
                    self.work[i * 3 + ch] = 255.0f32.min(self.work[i * 3 + ch] + (c[ch] as f64 * v) as f32);
                }
            }
            self.ring_pos[r] += speed;
            self.ring_amp[r] *= 0.975;
            if self.ring_pos[r] > 1.0 + width {
                self.ring_amp[r] = 0.0;
            }
        }
    }

    fn twinkle(&mut self, len: usize) {
        if self.star.len() != len {
            self.star = vec![0.0; len];
            self.star_hue = vec![0.0; len];
        }
        let pres = self.presence();
        let mut births = ((0.001 + self.high * self.high * 0.012 + if self.onset { 0.015 } else { 0.0 }) * len as f64 + self.rnd.next_double()).floor() as i32;
        if self.silent {
            births = 0;
        }
        for _ in 0..births {
            let at = self.rnd.next_int(len as i32) as usize;
            if self.star[at] < 0.3 {
                self.star[at] = (0.8 + 0.2 * self.rnd.next_double()) as f32;
                self.star_hue[at] = self.rnd.next_double() as f32;
            }
        }
        for i in 0..len {
            let bg = self.gradient(pos(i, len) * 0.5 + self.anim_time * 0.02);
            let night = 0.12 * pres;
            let s = self.star[i];
            let tw = s as f64 * (0.75 + 0.25 * (self.frame as f64 * 0.4 + i as f64).sin());
            let sc = self.gradient(self.star_hue[i] as f64);
            let r = (bg[0] as f64 * night + (255.0 * 0.6 + sc[0] as f64 * 0.4) * tw) as f32;
            let g = (bg[1] as f64 * night + (255.0 * 0.6 + sc[1] as f64 * 0.4) * tw) as f32;
            let b = (bg[2] as f64 * night + (255.0 * 0.6 + sc[2] as f64 * 0.4) * tw) as f32;
            set(&mut self.work, i, r, g, b);
            self.star[i] = s * 0.95;
        }
        self.anim_time += 0.02;
    }

    fn breathe(&mut self, len: usize) {
        self.breath_level += (self.vol.max(self.bass * 0.8) - self.breath_level) * 0.03;
        let rate = if self.bpm_sure { 1.0 / 30.0f64.max(self.beat_interval * 4.0) } else { 0.006 };
        self.breath_phase = frac(self.breath_phase + rate);
        let v = 1.0f64.min(self.presence() * 2.0) * (0.25 + 0.75 * self.breath_level) * (0.65 + 0.35 * sin01(self.breath_phase));
        let drift = self.frame as f64 * 0.0008;
        for i in 0..len {
            let c = self.gradient(pos(i, len) * 0.6 + drift);
            self.set_scaled(i, c, v);
        }
    }

    fn heartbeat(&mut self, len: usize) {
        let step = if self.bpm_sure { self.bpm_tick } else { self.beat };
        if step && !self.silent {
            self.heart_a = 1.0;
            self.heart_delay = 9;
        }
        if self.heart_delay > 0 {
            self.heart_delay -= 1;
            if self.heart_delay == 0 {
                self.heart_b = 0.65;
            }
        }
        self.heart_a *= 0.9;
        self.heart_b *= 0.9;
        let v = self.heart_a.max(self.heart_b) * 1.0f64.min(self.presence() * 3.0);
        let reach = 0.35 + 0.65 * v;
        let c = self.gradient(0.0);
        let edge = self.gradient(0.3);
        let base = 0.05 * self.presence();
        for i in 0..len {
            let d = (pos(i, len) - 0.5).abs() * 2.0;
            let k = if d < reach { 1.0 - d / reach } else { 0.0 };
            let lvl = v * (0.3 + 0.7 * k);
            let ch = |j: usize| (c[j] as f64 * lvl * (1.0 - d) + edge[j] as f64 * lvl * d + c[j] as f64 * base) as f32;
            let (r, g, b) = (ch(0), ch(1), ch(2));
            set(&mut self.work, i, r, g, b);
        }
    }

    fn kaleido(&mut self, len: usize) {
        if self.beat && self.bass > 0.7 && self.rnd.next_double() < 0.35 {
            self.kaleido_dir = -self.kaleido_dir;
        }
        self.kaleido_speed += ((0.002 + 0.02 * self.mid) * self.kaleido_dir - self.kaleido_speed) * 0.15;
        self.kaleido_pos += self.kaleido_speed;
        let slices = if len >= 60 { 6 } else if len >= 20 { 4 } else { 2 };
        let pres = 1.0f64.min(self.presence() * 1.8);
        for i in 0..len {
            let x = pos(i, len) * slices as f64;
            let sl = ((slices - 1) as f64).min(x.floor()) as i32;
            let mut t = x - sl as f64;
            if sl % 2 == 1 {
                t = 1.0 - t;
            }
            let v = pres * (0.55 + 0.45 * self.bass.max((1.0 - (t - 0.5).abs() * 2.0).powf(2.0)));
            let c = self.gradient(t * 0.5 + self.kaleido_pos);
            self.set_scaled(i, c, v);
        }
    }

    fn bpm_sweep(&mut self, len: usize) {
        let (ph, idx) = self.beat_phase();
        let eased = 0.5 - 0.5 * (PI * ph).cos();
        let at = if idx % 2 == 0 { eased } else { 1.0 - eased };
        let width = (1.5 / len as f64).max(0.22);
        let c = self.gradient(((idx / 2) % 6) as f64 / 6.0);
        let pres = 1.0f64.min(self.presence() * 3.0);
        for i in 0..len {
            let d = (pos(i, len) - at).abs() / width;
            let mut v = if d < 1.0 { (1.0 - d) * (1.0 - d) } else { 0.0 };
            v = (v + 0.08) * pres;
            self.set_scaled(i, c, v);
        }
    }

    // ---------------------------------------------------------------- helpers

    fn set_scaled(&mut self, i: usize, c: [i32; 3], v: f64) {
        set(&mut self.work, i, (c[0] as f64 * v) as f32, (c[1] as f64 * v) as f32, (c[2] as f64 * v) as f32);
    }

    fn gradient(&self, pos: f64) -> [i32; 3] {
        let stops = GRADIENTS[self.t.gradient.min(GRADIENTS.len() - 1)];
        let x = frac(pos + self.roll_offset + self.color_shift);
        lerp_stops(stops, x)
    }

    fn track(&self, r: f64, db: f64) -> f64 {
        if self.silent {
            return r;
        }
        if db > r { db } else { REF_MIN_DB.max(r - REF_FALL_DB) }
    }

    fn level(&self, db: f64, r: f64, gain_db: f64) -> f64 {
        self.level4(db, r, gain_db, 0.5)
    }

    fn level4(&self, db: f64, r: f64, gain_db: f64, range_scale: f64) -> f64 {
        if db < FLOOR_DB {
            return 0.0;
        }
        let range = 6.0f64.max(self.t.range_db * range_scale);
        let mut x = (db - (r - range)) / range;
        x = if x < 0.0 { 0.0 } else if x > 1.0 { 1.0 } else { x };
        let g = 0.0f64.max(0.9f64.min(self.t.gate / 255.0));
        x = if x <= g { 0.0 } else { (x - g) / (1.0 - g) };
        x *= x;
        1.0f64.min(x * 10f64.powf(gain_db / 20.0))
    }

    fn balance(&mut self, group: usize, raw: f64) -> f64 {
        self.balance_avg[group] += (raw - self.balance_avg[group]) * 0.005;
        let factor = 0.7f64.max(3.0f64.min(0.35 / 0.02f64.max(self.balance_avg[group])));
        1.0f64.min(raw * factor)
    }

    fn smooth(&self, cur: f64, target: f64) -> f64 {
        let decay = 0.3f64.max(0.97f64.min(self.t.decay));
        if target >= cur { target } else { cur * decay + target * (1.0 - decay) }
    }
}

/// Colour of an effect at position t (0..1) for the on-screen previews: the gradient, or the hue for Bass pulse.
pub fn preview_color(effect: usize, t: f64, tu: &Tuning) -> [i32; 3] {
    if effect == PULSE {
        return hsv(tu.hue as f64, 1.0, 1.0);
    }
    lerp_stops(GRADIENTS[tu.gradient.min(GRADIENTS.len() - 1)], t.clamp(0.0, 1.0))
}

fn lerp_stops(stops: &[i32], x: f64) -> [i32; 3] {
    let f = x * (stops.len() - 1) as f64;
    let i = (stops.len() - 2).min(f as usize);
    let t = f - i as f64;
    let (a, b) = (stops[i], stops[i + 1]);
    let ch = |s: i32| round(((a >> s) & 255) as f64 * (1.0 - t) + ((b >> s) & 255) as f64 * t) as i32;
    [ch(16), ch(8), ch(0)]
}

fn pack(c: [i32; 3]) -> i32 {
    (c[0] << 16) | (c[1] << 8) | c[2]
}

/// Draws a soft dot (about 1.5 LEDs wide) at pos 0..1, adding to what is there.
fn dot(px: &mut [f32], len: usize, pos: f64, rgb: i32, v: f64) {
    let f = pos * (len as f64 - 1.0);
    let i = f.floor() as i64;
    let t = f - i as f64;
    for k in 0..2 {
        let at = i + k;
        if at < 0 || at >= len as i64 {
            continue;
        }
        let at = at as usize;
        let w = (if k == 0 { 1.0 - t } else { t }) * v;
        px[at * 3] = 255.0f32.min(px[at * 3] + (((rgb >> 16) & 255) as f64 * w) as f32);
        px[at * 3 + 1] = 255.0f32.min(px[at * 3 + 1] + (((rgb >> 8) & 255) as f64 * w) as f32);
        px[at * 3 + 2] = 255.0f32.min(px[at * 3 + 2] + ((rgb & 255) as f64 * w) as f32);
    }
}

fn blur(px: &mut [f32], len: usize, radius: i64) {
    let mut tmp = vec![0f32; px.len()];
    let len = len as i64;
    for _ in 0..2 {
        for ch in 0..3usize {
            let mut sum = 0f32;
            let mut count = 0i32;
            for i in -radius..len + radius {
                let add = i + radius;
                let rem = i - radius - 1;
                if add >= 0 && add < len {
                    sum += px[add as usize * 3 + ch];
                    count += 1;
                }
                if rem >= 0 && rem < len {
                    sum -= px[rem as usize * 3 + ch];
                    count -= 1;
                }
                if i >= 0 && i < len {
                    tmp[i as usize * 3 + ch] = if count > 0 { sum / count as f32 } else { 0.0 };
                }
            }
        }
        px[..len as usize * 3].copy_from_slice(&tmp[..len as usize * 3]);
    }
}

fn sum_db(db: &[f64; 16], from: usize, to: usize) -> f64 {
    let mut p = 0.0;
    for d in &db[from..=to] {
        p += 10f64.powf(d / 10.0);
    }
    10.0 * (p + 1e-14).log10()
}

fn gain(v: f64, db: f64) -> f64 {
    1.0f64.min(v * 10f64.powf(db / 20.0))
}

fn pos(i: usize, len: usize) -> f64 {
    if len == 1 { 0.0 } else { i as f64 / (len - 1) as f64 }
}

fn log2(v: f64) -> f64 {
    v.ln() / 2f64.ln()
}

fn frac(v: f64) -> f64 {
    v - v.floor()
}

fn sin01(x: f64) -> f64 {
    ((2.0 * PI * x).sin() + 1.0) / 2.0
}

pub fn hsv(hue_deg: f64, s: f64, v: f64) -> [i32; 3] {
    let h = ((hue_deg % 360.0) + 360.0) % 360.0 / 60.0;
    let i = h as i32;
    let f = h - i as f64;
    let (p, q, t) = (v * (1.0 - s), v * (1.0 - s * f), v * (1.0 - s * (1.0 - f)));
    let (r, g, b) = match i {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    };
    [round(r * 255.0) as i32, round(g * 255.0) as i32, round(b * 255.0) as i32]
}

fn set(px: &mut [f32], i: usize, r: f32, g: f32, b: f32) {
    px[i * 3] = r;
    px[i * 3 + 1] = g;
    px[i * 3 + 2] = b;
}

fn to_byte(v: f32) -> u8 {
    if v <= 0.0 { 0 } else if v >= 255.0 { 255 } else { roundf(v) as u8 }
}

// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 LedSync contributors
//! Effects computed on the PC and streamed to WLED as raw pixel colours: a line-by-line port of
//! DirectEffects.java, keeping Java's float/double arithmetic so the lights look the same as on the phone.
//!
//! The LedFx-based effects are adapted from LedFx (https://github.com/LedFx/LedFx),
//! Copyright (C) the LedFx developers, licensed under the GNU GPL v3. See NOTICE.md.

use crate::analyzer::{Frame, FFT_SIZE};
use crate::jmath::{round, roundf, JRandom};
use crate::drops;
use crate::tuning::{Tuning, CLOCK_DROP_EFFECT, CLOCK_DROP_OFF, CLOCK_DROP_SHOW};
use std::f64::consts::PI;

/// (Italian, English) names and descriptions, in effect-number order.
pub const NAMES: [(&str, &str); 45] = [
    ("Pulsazione bassi", "Bass pulse"), ("Energy", "Energy"), ("Scroll", "Scroll"), ("Wavelength", "Wavelength"),
    ("Bands", "Bands"), ("Power", "Power"), ("Rain", "Rain"), ("Magnitude", "Magnitude"),
    ("Strobo sul battito", "Beat strobe"), ("Melt", "Melt"), ("Pitch Spectrum", "Pitch Spectrum"), ("VU meter", "VU meter"),
    ("Spettro (16 bande)", "Spectrum (16 bands)"), ("Equalizer", "Equalizer"), ("Blocks", "Blocks"), ("Blade Power", "Blade Power"),
    ("Energy 2", "Energy 2"), ("Fuoco", "Fire"), ("Lava lamp", "Lava lamp"), ("Marching", "Marching"),
    ("Water", "Water"), ("Real Strobe", "Real Strobe"), ("Bar", "Bar"), ("Scan", "Scan"),
    ("Hierarchy", "Hierarchy"), ("Crawler", "Crawler"), ("BPM Flash", "BPM Flash"), ("BPM Chase", "BPM Chase"),
    ("Fuochi d'artificio", "Fireworks"), ("Meteore", "Meteors"), ("Onde sul battito", "Beat ripples"), ("Cielo stellato", "Starry sky"),
    ("Respiro", "Breathe"), ("Battito cardiaco", "Heartbeat"), ("Caleidoscopio", "Kaleidoscope"), ("BPM Sweep", "BPM Sweep"),
    ("Parole a tempo", "Words on the beat"),
    ("Aurora boreale", "Northern lights"), ("Palline rimbalzanti", "Bouncing balls"), ("Psichedelico", "Psychedelic"), ("Fulmini", "Lightning"),
    ("Coriandoli", "Confetti"), ("Onde del mare", "Ocean waves"), ("Elica DNA", "DNA helix"), ("Tunnel", "Tunnel"),
];
pub const DESCRIPTIONS: [(&str, &str); 45] = [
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
    ("Le parole dell'orologio a ritmo", "The clock's words light up in time"),
    ("Tende di luce che ondeggiano piano", "Curtains of light swaying slowly"),
    ("Palline lanciate in alto dai bassi", "Balls kicked up by the bass"),
    ("Colori liquidi che si mescolano", "Liquid colours blending"),
    ("Saette sui colpi più forti", "Bolts on the hardest hits"),
    ("Puntini colorati a ogni colpo", "Colour dots on every hit"),
    ("Onde calme, schiuma sui bassi", "Calm waves, foam on the bass"),
    ("Due fili che girano a tempo", "Two strands twisting in time"),
    ("Anelli che corrono fuori a tempo", "Rings rushing outwards in time"),
];
pub const COUNT: usize = 45;

/// Effects shown first; all the others are under "Altri effetti".
pub const MAIN_EFFECTS: [usize; 6] = [0, 1, 5, 2, 17, 6];
pub const CATEGORY_NAMES: [(&str, &str); 4] =
    [("Bassi e ritmo", "Bass and rhythm"), ("Classici LedFx", "LedFx classics"), ("Frequenze", "Frequencies"), ("Atmosfera", "Ambience")];
pub const CATEGORIES: [&[usize]; 4] = [
    &[0, 26, 27, 35, 44, 38, 40, 41, 36, 33, 15, 8, 21, 22, 7, 24],
    &[1, 2, 3, 5, 6, 10, 20],
    &[4, 13, 14, 12, 11],
    &[37, 39, 42, 43, 28, 29, 30, 34, 31, 32, 9, 16, 17, 18, 19, 25],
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
pub const WORDS: usize = 36;
pub const AURORA: usize = 37;
pub const BALLS: usize = 38;
pub const PLASMA: usize = 39;
pub const LIGHTNING: usize = 40;
pub const CONFETTI: usize = 41;
pub const OCEAN: usize = 42;
pub const DNA: usize = 43;
pub const TUNNEL: usize = 44;

/// Effects that have their own 2D version on a grid instead of rings from the centre.
pub const NATIVE_2D: [usize; 25] = [METEOR, FIREWORKS, RAIN, FIRE, TWINKLE, RIPPLE, WATER, LAVA, KALEIDO, HEARTBEAT, BPM_SWEEP, VU, SCROLL,
    WORDS, EQUALIZER, BANDS, SPECTRUM, AURORA, BALLS, PLASMA, LIGHTNING, CONFETTI, OCEAN, DNA, TUNNEL];

pub fn native_on_matrix(effect: usize) -> bool {
    NATIVE_2D.contains(&effect)
}

/// Effects with their own fixed colours, which "colours on the beat" does not change.
pub fn follows_beat_colors(effect: usize) -> bool {
    !matches!(effect, MELT | VU | SPECTRUM | BLADE | ENERGY2 | FIRE | LAVA | MARCHING | CRAWLER)
}

/// Effects used by the automatic change: the ones that follow the music best.
pub const PARTY: [usize; 29] = [PULSE, ENERGY, POWER, SCROLL, FIRE, RAIN, ENERGY2, BLADE, EQUALIZER, BANDS, MAGNITUDE, MARCHING, BAR, SCAN,
    LAVA, BPM_FLASH, BPM_CHASE, FIREWORKS, METEOR, RIPPLE, HEARTBEAT, KALEIDO, BPM_SWEEP, BALLS, PLASMA, LIGHTNING, CONFETTI, DNA, TUNNEL];

pub const GRADIENT_NAMES: [(&str, &str); 19] = [
    ("RGB classico", "Classic RGB"), ("Arcobaleno", "Rainbow"), ("Dancefloor", "Dancefloor"), ("Plasma", "Plasma"), ("Oceano", "Ocean"),
    ("Tramonto", "Sunset"), ("Fuoco", "Fire"), ("Foresta", "Forest"), ("Aurora", "Aurora"),
    ("Neon", "Neon"), ("Cyberpunk", "Cyberpunk"), ("Vaporwave", "Vaporwave"), ("Galassia", "Galaxy"), ("Ghiaccio", "Ice"),
    ("Tropicale", "Tropical"), ("Pastello", "Pastel"), ("Ciliegio", "Cherry blossom"), ("Natale", "Christmas"), ("Italia", "Italy"),
];
pub const GRADIENTS: [&[i32]; 19] = [
    &[0xFF0000, 0x00FF00, 0x0000FF],
    &[0xFF0000, 0xFFFF00, 0x00FF00, 0x00FFFF, 0x0000FF, 0xFF00FF],
    &[0xFF0000, 0xFF0080, 0x0000FF],
    &[0x0000FF, 0x8000FF, 0xFF0080, 0xFF8000],
    &[0x000080, 0x0060FF, 0x00FFFF],
    &[0xFF4000, 0xFF0060, 0x8000FF],
    &[0xFF0000, 0xFF6000, 0xFFD000],
    &[0x00FF40, 0xA0FF00, 0xFFFF00],
    &[0x00FF80, 0x0080FF, 0x8000FF],
    &[0xFF00FF, 0x8000FF, 0x00FFFF],
    &[0xFF0080, 0xFFE000, 0x00F0FF],
    &[0xFF71CE, 0xB967FF, 0x01CDFE, 0x05FFA1],
    &[0x2000A0, 0x8000FF, 0xFF0080, 0xFF90D0],
    &[0xFFFFFF, 0x80E0FF, 0x0080FF, 0x0020A0],
    &[0xFF6000, 0xFF0060, 0x00E0C0],
    &[0xFF8080, 0xFFE080, 0x80FFA0, 0x80C0FF, 0xD080FF],
    &[0xFF3080, 0xFFB0D8, 0xFF60A0],
    // repeated stops keep the colours apart: red to green would otherwise pass through brown
    &[0xFF0000, 0xFF0000, 0x00FF20, 0x00FF20, 0xFFB000, 0xFFB000],
    &[0x00C040, 0x00C040, 0xE0E0E0, 0xE0E0E0, 0xFF0000, 0xFF0000],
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
const MAX_Q: usize = 128;
const BALLS_MAX: usize = 5;
const UNMASK_FRAMES: i32 = 250; // "effect on the whole clock": 5 s
const UNMASK_FADE: i32 = 25; // half a second to open and close
const SHOW_FULL: i32 = 110; // drop show on a word clock: ~2.2 s fully lit
const SHOW_FADE: i32 = 90; // then ~1.8 s fading back

/// Italian 11x10 word clock face (the IlGiurgi/wordclock layout): x, y, length of each word.
const IT_WORDS: [[usize; 3]; 24] = [
    [0, 0, 4], [5, 0, 2], [8, 0, 3],       // 0 SONO, 1 LE, 2 ORE
    [0, 1, 1], [2, 1, 4], [7, 1, 3],       // 3 È, 4 LUNA, 5 DUE
    [0, 2, 3], [3, 2, 4], [7, 2, 4],       // 6 TRE, 7 OTTO, 8 NOVE
    [0, 3, 5], [5, 3, 6],                  // 9 DIECI, 10 UNDICI
    [0, 4, 6], [6, 4, 5],                  // 11 DODICI, 12 SETTE
    [0, 5, 7], [8, 5, 3],                  // 13 QUATTRO, 14 SEI
    [0, 6, 6], [7, 6, 4],                  // 15 CINQUE (hours), 16 MENO
    [0, 7, 1], [2, 7, 2], [5, 7, 6],       // 17 E, 18 UN, 19 QUARTO
    [0, 8, 5], [5, 8, 6],                  // 20 VENTI, 21 CINQUE (minutes)
    [0, 9, 5], [6, 9, 5],                  // 22 DIECI (minutes), 23 MEZZA
];
/// Word index for hours 0..11 on the Italian face (1 is "È L'UNA", handled apart).
const IT_HOUR: [usize; 12] = [11, 4, 5, 6, 13, 15, 14, 12, 7, 8, 9, 10];
/// Minute words for 0, 5, ..., 55.
const IT_MIN: [&[usize]; 12] = [&[], &[17, 21], &[17, 22], &[17, 18, 19], &[17, 20], &[17, 20, 21], &[17, 23],
    &[16, 20, 21], &[16, 20], &[16, 18, 19], &[16, 22], &[16, 21]];

/// Words of the current time as the Italian clock shows it, and how many minute dots (0..4).
pub fn italian_time_words(hour: i32, minute: i32) -> (Vec<usize>, i32) {
    let dots = minute % 5;
    let five = (minute / 5) as usize;
    let hour = if minute >= 35 { (hour + 1) % 24 } else { hour };
    let h12 = (hour % 12) as usize;
    let mut list = Vec::new();
    if h12 == 1 {
        list.extend([3, 4]); // È L'UNA
    } else {
        list.extend([0, 1, IT_HOUR[h12]]); // SONO LE ...
    }
    if five == 0 && h12 != 1 {
        list.push(2); // ORE
    }
    list.extend_from_slice(IT_MIN[five]);
    (list, dots)
}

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
    drop_effects: bool,
    clock_time_only: bool,
    clock_drop: i32,
}

impl From<&Tuning> for T {
    fn from(t: &Tuning) -> Self {
        T {
            range_db: t.range_db, bass_db: t.bass_db, mid_db: t.mid_db, treble_db: t.treble_db, gate: t.gate, decay: t.decay,
            gradient: t.gradient, mirror: t.mirror, blur: t.blur, roll: t.roll, additive: t.additive, scroll_speed: t.scroll_speed,
            beat_colors: t.beat_colors, drop_effects: t.drop_effects, clock_time_only: t.clock_time_only, clock_drop: t.clock_drop,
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

    // build-up and drop (on top of any effect)
    drop_hold: Vec<f32>, drop_hold_valid: bool,
    drop_dim: f64, drop_follow: f64, drop_flash: f64,
    drop_seen: i32, drop_beats: i32, lift_seen: i32,
    /// True on the frame the analyser found a drop or a comeback.
    lift_now: bool,

    // native 2D effects for matrices
    q_x: [f64; MAX_Q], q_y: [f64; MAX_Q], q_vx: [f64; MAX_Q], q_vy: [f64; MAX_Q], q_life: [f64; MAX_Q], q_fade: [f64; MAX_Q],
    q_color: [i32; MAX_Q], q_rocket: [bool; MAX_Q],
    q_count: usize, grid_w: usize, grid_h: usize, grid_effect: i64,
    /// canvas: what stays from frame to frame (trails); pix: the frame being drawn.
    canvas: Vec<f32>, pix: Vec<f32>, heat2: Vec<f32>, star2: Vec<f32>, star_hue2: Vec<f32>,
    wave2_a: Vec<f64>, wave2_b: Vec<f64>,
    scroll_acc: f64, vu_peak: f64,
    ring2_x: [f64; 8], ring2_y: [f64; 8], ring2_r: [f64; 8], ring2_amp: [f64; 8], ring2_col: [f64; 8], ring2_next: usize,
    blob_x: [f64; 4], blob_y: [f64; 4], blob_vx: [f64; 4], blob_vy: [f64; 4], blob_size: f64,

    // effects drawn once for strips and grids
    aurora_t: f64, aurora_lvl: f64,
    ball_y: [f64; BALLS_MAX], ball_v: [f64; BALLS_MAX], ball_x: [f64; BALLS_MAX], ball_vx: [f64; BALLS_MAX], balls_ready: bool,
    plasma_t: f64,
    bolt_age: i32, bolt_path: [i32; 256], branch_path: [i32; 256], branch_from: i32, branch_to: i32,
    bolt_jag: Vec<f32>, bolt_start: usize, bolt_end: usize, bolt_tint: i32,
    ocean_t: f64, dna_t: f64, dna_pulse: f64, tunnel_pos: f64, tunnel_pulse: f64,

    // word clock: only the time, everything on the drop
    time_mask: [bool; 110], time_mask_minute: i32, time_mask_dots: i32,
    clock_px: Vec<f32>,
    unmask_left: i32,
    flash_only_time: bool,

    // Words on the beat
    word_cells: Vec<Vec<usize>>, word_level: Vec<f32>, word_hue: Vec<f32>, letter_spark: Vec<f32>,
    italian_face: bool,
    time_flash: f64, dot_level: f64, dot_rgb: i32,
    words_w: i64, words_len: i64,
    show_age: i32, show_beat_frame: i64,
    /// Fixed (hour, minute) instead of the PC clock, for tests.
    pub fixed_time: Option<(i32, i32)>,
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
            drop_hold: Vec::new(), drop_hold_valid: false, drop_dim: 0.0, drop_follow: 1.0, drop_flash: 0.0, drop_seen: 0, drop_beats: 0,
            lift_seen: -1, lift_now: false,
            q_x: [0.0; MAX_Q], q_y: [0.0; MAX_Q], q_vx: [0.0; MAX_Q], q_vy: [0.0; MAX_Q], q_life: [0.0; MAX_Q], q_fade: [0.0; MAX_Q],
            q_color: [0; MAX_Q], q_rocket: [false; MAX_Q], q_count: 0, grid_w: 0, grid_h: 0, grid_effect: -1,
            canvas: Vec::new(), pix: Vec::new(), heat2: Vec::new(), star2: Vec::new(), star_hue2: Vec::new(), wave2_a: Vec::new(),
            wave2_b: Vec::new(), scroll_acc: 0.0, vu_peak: 0.0, ring2_x: [0.0; 8], ring2_y: [0.0; 8], ring2_r: [0.0; 8], ring2_amp: [0.0; 8],
            ring2_col: [0.0; 8], ring2_next: 0, blob_x: [0.0; 4], blob_y: [0.0; 4], blob_vx: [0.0; 4], blob_vy: [0.0; 4], blob_size: 0.0,
            aurora_t: 0.0, aurora_lvl: 0.0, ball_y: [0.0; BALLS_MAX], ball_v: [0.0; BALLS_MAX], ball_x: [0.0; BALLS_MAX],
            ball_vx: [0.0; BALLS_MAX], balls_ready: false, plasma_t: 0.0, bolt_age: 1000, bolt_path: [0; 256], branch_path: [0; 256],
            branch_from: -1, branch_to: -1, bolt_jag: Vec::new(), bolt_start: 0, bolt_end: 0, bolt_tint: 0,
            ocean_t: 0.0, dna_t: 0.0, dna_pulse: 0.0, tunnel_pos: 0.0, tunnel_pulse: 0.0,
            time_mask: [false; 110], time_mask_minute: -1, time_mask_dots: 0, clock_px: Vec::new(), unmask_left: 0, flash_only_time: false,
            word_cells: Vec::new(), word_level: Vec::new(), word_hue: Vec::new(), letter_spark: Vec::new(), italian_face: false,
            time_flash: 0.0, dot_level: 0.0, dot_rgb: 0xFFE6C8, words_w: -1, words_len: -1, show_age: -1, show_beat_frame: 0,
            fixed_time: None,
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
        self.update_drop(a);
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
        mirror && !matches!(effect, PULSE | STROBE | SPECTRUM | HIERARCHY | EQUALIZER | BLOCKS | HEARTBEAT | BREATHE | KALEIDO | WORDS | TUNNEL)
    }

    /// Renders on a grid of w columns, row by row from the top left (pixel = row * w + column).
    /// Equalizer, Bands and Spectrum become vertical bars, one per column, with a falling peak dot. The effects
    /// in NATIVE_2D have their own 2D versions. Every other effect is drawn as rings from the centre.
    /// LEDs after the last full row (e.g. the 4 minute dots of a word clock) get the centre colour.
    pub fn render_matrix(&mut self, effect: usize, n: usize, w: usize, hue: f64, tu: &Tuning, out: &mut [u8]) {
        self.t = T::from(tu);
        self.render_grid(effect, n, w, hue, tu, out);
        let h = 1.max(n / w);
        self.flash_only_time = false;
        if self.t.clock_time_only && w == 11 && h == 10 && effect != WORDS {
            self.time_only(out, n, w, h);
        }
    }

    fn render_grid(&mut self, effect: usize, n: usize, w: usize, hue: f64, tu: &Tuning, out: &mut [u8]) {
        let h = 1.max(n / w);
        out[..n * 3].fill(0);
        if self.render_native_2d(effect, n, w, h, out) {
            return;
        }
        if effect == EQUALIZER || effect == BANDS || effect == SPECTRUM {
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
                let mut v = 1.0f64.min(1.6 * sum / (to - from) as f64) as f32;
                if effect == SPECTRUM {
                    v = self.spec[15.min(c * 16 / w)] as f32;
                }
                self.col_level[c] = v.max(self.col_level[c] * 0.82);
                let height = self.col_level[c] * h as f32;
                self.col_peak[c] = height.max(self.col_peak[c] - 0.12);
                let col = if effect == SPECTRUM {
                    hsv(15.min(c * 16 / w) as f64 * 300.0 / 16.0, 1.0, 1.0)
                } else {
                    self.gradient(if w == 1 { 0.0 } else { c as f64 / (w - 1) as f64 })
                };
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
            WORDS => {
                let mut work = std::mem::take(&mut self.work);
                self.words_beat(&mut work, len, len);
                self.work = work;
            }
            AURORA | BALLS | PLASMA | LIGHTNING | CONFETTI | OCEAN | DNA | TUNNEL => self.strip_2d(effect, len),
            _ => self.pulse(len, hue),
        }

        if self.t.blur > 0 && !matches!(effect, PULSE | STROBE | HIERARCHY | REAL_STROBE | HEARTBEAT | BREATHE | WORDS | LIGHTNING | CONFETTI) {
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

    // ================================================================== build-up and drop (on top of any effect)

    /// Follows the analyser's drop detector: how calm the lights are during a build-up, and the flashes on the drop.
    fn update_drop(&mut self, a: &Frame) {
        let p = if a.drop_state == drops::BUILD && !self.silent { a.drop_progress } else { 0.0 };
        // the further the build-up, the slower and dimmer the lights: the drop then hits harder
        self.drop_dim = 1.0 - 0.55 * p;
        self.drop_follow = 1.0 - 0.9 * p;
        self.drop_flash *= 0.78;
        if a.drop_count != self.drop_seen {
            // the drop: full white
            self.drop_seen = a.drop_count;
            self.drop_flash = 1.0;
            self.drop_beats = 0;
        } else if a.drop_state == drops::DROP && self.drop_beats < 7 {
            // then a white flash on each of the next beats, weaker each time
            let hit = if self.bpm_sure { self.bpm_tick } else { self.beat };
            if hit {
                self.drop_flash = self.drop_flash.max(0.85 - 0.1 * self.drop_beats as f64);
                self.drop_beats += 1;
            }
        }
        if self.silent {
            self.drop_flash = 0.0;
        }
        let lifts = a.drop_lifts;
        self.lift_now = self.lift_seen >= 0 && lifts != self.lift_seen && !self.silent; // not for one found before this light started
        self.lift_seen = lifts;
    }

    /// Adds the build-up and drop to a rendered frame of `n` pixels: during a build-up the picture moves slower
    /// and gets darker, on the drop the whole light flashes white, then flashes on the beats for about a bar
    /// and a half. Call once per frame after render or render_matrix.
    pub fn apply_drop(&mut self, out: &mut [u8], n: usize) {
        let len = n * 3;
        if !self.t.drop_effects || (self.drop_follow > 0.99 && self.drop_flash < 0.01) {
            self.drop_hold_valid = false;
            return;
        }
        if self.drop_hold.len() != len {
            self.drop_hold = vec![0.0; len];
            self.drop_hold_valid = false;
        }
        if !self.drop_hold_valid {
            for i in 0..len {
                self.drop_hold[i] = out[i] as f32;
            }
            self.drop_hold_valid = true;
        }
        let (follow, dim, flash) = (self.drop_follow as f32, self.drop_dim as f32, 1.0f64.min(self.drop_flash) as f32);
        for i in 0..len {
            self.drop_hold[i] += (out[i] as f32 - self.drop_hold[i]) * follow;
            let v = self.drop_hold[i] * dim;
            let px = i / 3;
            let dark = self.flash_only_time
                && if px < self.time_mask.len() { !self.time_mask[px] } else { (px - self.time_mask.len()) as i32 >= self.time_mask_dots };
            out[i] = if dark { 0 } else { to_byte(v + (255.0 - v) * flash) };
        }
    }

    fn now(&self) -> (i32, i32) {
        self.fixed_time.unwrap_or_else(crate::jmath::local_hour_minute)
    }

    // ================================================================== native 2D effects for matrices

    /// Sizes the grid buffers for a w x h picture; everything is reset when the size or the effect changes.
    fn setup_grid(&mut self, w: usize, h: usize, effect: usize) {
        if w != self.grid_w || h != self.grid_h || effect as i64 != self.grid_effect {
            self.grid_w = w;
            self.grid_h = h;
            self.grid_effect = effect as i64;
            self.canvas = vec![0.0; w * h * 3];
            self.pix = vec![0.0; w * h * 3];
            self.heat2 = vec![0.0; w * h];
            self.star2 = vec![0.0; w * h];
            self.star_hue2 = vec![0.0; w * h];
            self.wave2_a = vec![0.0; w * h];
            self.wave2_b = vec![0.0; w * h];
            self.q_count = 0;
            self.balls_ready = false;
            self.ring2_amp = [0.0; 8];
            for b in 0..self.blob_x.len() {
                self.blob_x[b] = self.rnd.next_double() * (w as f64 - 1.0);
                self.blob_y[b] = self.rnd.next_double() * (h as f64 - 1.0);
                let a = self.rnd.next_double() * 2.0 * PI;
                self.blob_vx[b] = a.cos();
                self.blob_vy[b] = a.sin();
            }
        }
    }

    fn render_native_2d(&mut self, effect: usize, n: usize, w: usize, h: usize, out: &mut [u8]) -> bool {
        if !native_on_matrix(effect) || matches!(effect, EQUALIZER | BANDS | SPECTRUM) {
            return false;
        }
        self.frame += 1;
        self.roll_offset = (self.roll_offset + self.t.roll as f64 * 0.002) % 1.0;
        self.setup_grid(w, h, effect);
        self.pix.fill(0.0);
        match effect {
            METEOR => self.comets_2d(),
            FIREWORKS => self.fireworks_2d(),
            RAIN => self.rain_2d(),
            FIRE => self.fire_2d(),
            TWINKLE => self.stars_2d(),
            RIPPLE => self.ripples_2d(),
            WATER => self.water_2d(),
            LAVA => self.lava_2d(),
            KALEIDO => self.kaleido_2d(),
            HEARTBEAT => self.heart_2d(),
            BPM_SWEEP => self.sweep_2d(),
            VU => self.vu_2d(),
            SCROLL => self.spectrogram_2d(),
            _ => self.draw_any_grid(effect),
        }
        let dots = if effect == WORDS {
            let mut pix = std::mem::take(&mut self.pix);
            let d = self.words_beat(&mut pix, w, w * h);
            self.pix = pix;
            d
        } else {
            -1
        };
        let (mut r, mut g, mut b) = (0i64, 0i64, 0i64);
        for i in 0..w * h {
            out[i * 3] = to_byte(self.pix[i * 3]);
            out[i * 3 + 1] = to_byte(self.pix[i * 3 + 1]);
            out[i * 3 + 2] = to_byte(self.pix[i * 3 + 2]);
            r += out[i * 3] as i64;
            g += out[i * 3 + 1] as i64;
            b += out[i * 3 + 2] as i64;
        }
        // LEDs after the grid (e.g. the minute dots of a word clock): the average colour, a little boosted
        let k = 1.6 / (w * h) as f64;
        for i in w * h..n {
            out[i * 3] = to_byte((r as f64 * k) as f32);
            out[i * 3 + 1] = to_byte((g as f64 * k) as f32);
            out[i * 3 + 2] = to_byte((b as f64 * k) as f32);
        }
        if dots >= 0 {
            // word clock: the minute dots belong to the time, dark otherwise
            self.write_dots(out, w * h, n, dots);
        }
        true
    }

    // ================================================================== effects drawn once for strips and grids

    /// The newer effects are written once, on a w x h grid: on a strip they run on a grid one row high
    /// (strip_2d), on a matrix they use its real shape.
    fn draw_any_grid(&mut self, effect: usize) {
        match effect {
            AURORA => self.aurora_2d(),
            BALLS => self.balls_2d(),
            PLASMA => self.plasma_2d(),
            LIGHTNING => self.lightning_2d(),
            CONFETTI => self.confetti_2d(),
            OCEAN => self.ocean_2d(),
            DNA => self.dna_2d(),
            TUNNEL => self.tunnel_2d(),
            _ => {}
        }
    }

    /// Runs a grid effect on a strip of `len` pixels (a grid one row high) into work.
    fn strip_2d(&mut self, effect: usize, len: usize) {
        self.setup_grid(len, 1, effect);
        self.pix.fill(0.0);
        self.draw_any_grid(effect);
        self.work[..len * 3].copy_from_slice(&self.pix[..len * 3]);
    }

    /// Grid positions in 0..span along the longer side, so shapes keep their proportions on any grid.
    fn grid_unit(&self) -> f64 {
        1.0 / (1.max(self.grid_w.max(self.grid_h) as i64 - 1)) as f64
    }

    /// Northern lights: soft curtains of colour that sway and fold slowly; they hang lower and brighter on loud parts, and shimmer on the highs.
    fn aurora_2d(&mut self) {
        let (w, h) = (self.grid_w, self.grid_h);
        self.aurora_t += 0.004 + 0.02 * self.mid;
        self.aurora_lvl += (self.vol.max(self.bass * 0.8) - self.aurora_lvl) * 0.04; // follows the song slowly: no flashing
        let pres = 1.0f64.min(self.presence() * 1.8);
        // a long strip gets more folds than an 11-column clock
        let span = if h == 1 { 1.5f64.max(w as f64 / 40.0) } else { 1.0 };
        let unit = if w > 1 { span / (w - 1) as f64 } else { 0.0 };
        for x in 0..w {
            let u = x as f64 * unit;
            let c1 = sin01(u * 1.3 + self.aurora_t * 0.7);
            let c2 = sin01(u * 2.9 - self.aurora_t * 1.1 + 0.3);
            let c3 = sin01(u * 0.6 + self.aurora_t * 0.4 + 0.7);
            let curtain = 1.4f64.min((c1 * 0.5 + c2 * 0.3 + c3 * 0.2).powf(2.2) * 1.8); // narrow bright folds
            let col = self.gradient(u * 0.35 + self.aurora_t * 0.05 + c2 * 0.15);
            let bottom = (h as f64 - 1.0) * 1.0f64.min(0.45 + 0.3 * c3 + 0.25 * self.bass); // where the curtain ends
            for y in 0..h {
                let yf = y as f64;
                // brightest at the lower edge of the curtain, like a real aurora
                let fall = if h == 1 {
                    1.0
                } else if yf <= bottom {
                    0.3 + 0.7 * yf / 1.0f64.max(bottom)
                } else {
                    0.0f64.max(1.0 - (yf - bottom) / 1.5)
                };
                let shimmer = 1.0 + self.high * 0.6 * (self.rnd.next_double() - 0.5);
                let v = pres * (0.06 + 1.0f64.min(curtain * fall * shimmer * (0.7 + 0.9 * self.aurora_lvl)));
                set2(&mut self.pix, w, x, y, col, 1.0f64.min(v));
            }
        }
    }

    /// Bouncing balls: every beat kicks the lowest ball up, as high as the bass is strong; they fall back and bounce. Up is along the strip, or up the grid.
    fn balls_2d(&mut self) {
        let (w, h) = (self.grid_w, self.grid_h);
        let strip = h == 1;
        let count = if strip { if w >= 60 { 5 } else { 3 } } else { 2.max(BALLS_MAX.min(w / 3)) };
        if !self.balls_ready {
            for b in 0..BALLS_MAX {
                self.ball_y[b] = 0.0;
                self.ball_v[b] = 0.0;
                self.ball_x[b] = (b as f64 + 0.5) / count as f64 * (w as f64 - 1.0);
                self.ball_vx[b] = (self.rnd.next_double() - 0.5) * 0.08;
            }
            self.balls_ready = true;
        }
        let g = 0.003; // heights per frame squared: a jump to the top lasts about a second
        let step = if self.bpm_sure { self.bpm_tick } else { self.beat };
        if step && !self.silent {
            let mut low = 0;
            for b in 1..count {
                if self.ball_y[b] + self.ball_v[b] * 8.0 < self.ball_y[low] + self.ball_v[low] * 8.0 {
                    low = b;
                }
            }
            self.ball_v[low] = self.ball_v[low].max((2.0 * g * (0.35 + 0.65 * self.bass)).sqrt());
        } else if self.onset && !self.silent && self.mid > 0.5 {
            let b = self.rnd.next_int(count as i32) as usize; // a little hop on the snares
            self.ball_v[b] = self.ball_v[b].max((2.0 * g * 0.2).sqrt());
        }
        for b in 0..count {
            self.ball_v[b] -= g;
            self.ball_y[b] += self.ball_v[b];
            if self.ball_y[b] < 0.0 {
                self.ball_y[b] = 0.0;
                self.ball_v[b] = -self.ball_v[b] * 0.55;
                if self.ball_v[b] < 0.012 {
                    self.ball_v[b] = 0.0;
                }
            }
            if self.ball_y[b] > 1.0 {
                self.ball_y[b] = 1.0;
                self.ball_v[b] = -self.ball_v[b].abs() * 0.5;
            }
            if !strip {
                self.ball_x[b] += self.ball_vx[b];
                if self.ball_x[b] < 0.0 || self.ball_x[b] > w as f64 - 1.0 {
                    self.ball_vx[b] = -self.ball_vx[b];
                    self.ball_x[b] = 0.0f64.max((w as f64 - 1.0).min(self.ball_x[b]));
                }
            }
        }
        self.fade_canvas(if strip { 0.7 } else { 0.62 });
        let v = 1.0f64.min(self.presence() * 3.0);
        for b in 0..count {
            let c = pack(self.gradient(b as f64 / count as f64));
            if strip {
                let at = self.ball_y[b] * (w as f64 - 1.0);
                dot2(&mut self.canvas, w, h, at, 0.0, c, v);
                if w >= 60 {
                    // a bit wider on long strips, so a ball is more than one LED
                    dot2(&mut self.canvas, w, h, at - 1.0, 0.0, c, v * 0.5);
                    dot2(&mut self.canvas, w, h, at + 1.0, 0.0, c, v * 0.5);
                }
            } else {
                let (bx, by) = (self.ball_x[b], (1.0 - self.ball_y[b]) * (h as f64 - 1.0));
                dot2(&mut self.canvas, w, h, bx, by, c, v * 1.4);
                // a soft halo, so a ball reads as a ball on a small grid
                dot2(&mut self.canvas, w, h, bx - 1.0, by, c, v * 0.25);
                dot2(&mut self.canvas, w, h, bx + 1.0, by, c, v * 0.25);
                dot2(&mut self.canvas, w, h, bx, by - 1.0, c, v * 0.25);
                dot2(&mut self.canvas, w, h, bx, by + 1.0, c, v * 0.25);
            }
        }
        self.canvas_to_pix();
    }

    /// Psychedelic: the classic "plasma", liquid colours that blend and flow; faster with the mids, a jolt on every bass hit.
    fn plasma_2d(&mut self) {
        let (w, h) = (self.grid_w, self.grid_h);
        self.plasma_t += 0.01 + 0.05 * self.mid + if self.beat { 0.08 * self.bass } else { 0.0 };
        let pres = 1.0f64.min(self.presence() * 1.8);
        let span = if h == 1 { 2.0f64.max(w as f64 / 30.0) } else { 2.2 };
        let unit = self.grid_unit() * span;
        let t = self.plasma_t;
        let cx = (w as f64 - 1.0) * unit / 2.0 + 0.4 * (t * 0.3).sin();
        let cy = (h as f64 - 1.0) * unit / 2.0 + 0.4 * (t * 0.23).cos();
        for y in 0..h {
            for x in 0..w {
                let (u, q) = (x as f64 * unit, y as f64 * unit);
                let p = (u * 3.0 + t).sin() + (q * 2.3 - t * 1.3).sin() + ((u + q) * 2.0 + t * 0.7).sin()
                    + ((u - cx).hypot(q - cy) * 4.0 - t * 1.7).sin();
                let f = (p + 4.0) / 8.0; // 0..1
                let c = self.gradient(f + t * 0.03);
                let v = pres * (0.45 + 0.55 * self.bass.max(self.vol * 0.7)) * (0.5 + 0.5 * sin01(f * 3.0));
                set2(&mut self.pix, w, x, y, c, v);
            }
        }
    }

    /// Lightning: the hardest hits strike a jagged white bolt that flickers twice, like a real one, and light up the stormy sky.
    fn lightning_2d(&mut self) {
        let (w, h) = (self.grid_w, self.grid_h);
        let strike = self.beat && !self.silent && self.bolt_age > 6 && (self.bass > 0.55 || self.rnd.next_double() < 0.3);
        if strike {
            self.bolt_age = 0;
            let gp = self.rnd.next_double();
            self.bolt_tint = pack(self.gradient(gp));
            if h == 1 {
                if self.bolt_jag.len() != w {
                    self.bolt_jag = vec![0.0; w];
                }
                let len = 2.max((w as f64 * (0.15 + 0.35 * self.bass)) as usize);
                self.bolt_start = self.rnd.next_int(1.max(w as i32 - len as i32 + 1)) as usize;
                self.bolt_end = w.min(self.bolt_start + len);
                for x in self.bolt_start..self.bolt_end {
                    self.bolt_jag[x] = (0.35 + 0.65 * self.rnd.next_double()) as f32;
                }
            } else {
                let mut x = 1 + self.rnd.next_int(1.max(w as i32 - 2));
                for y in 0..h.min(self.bolt_path.len()) {
                    self.bolt_path[y] = x;
                    x = 0.max((w as i32 - 1).min(x + self.rnd.next_int(3) - 1));
                }
                self.branch_from = -1;
                if h >= 5 && self.rnd.next_double() < 0.7 {
                    // a side branch from the upper half
                    let hi = h as i32;
                    self.branch_from = hi / 4 + self.rnd.next_int(1.max(hi / 4));
                    self.branch_to = (hi - 1).min(self.branch_from + 2 + self.rnd.next_int(1.max(hi / 2)));
                    let dir = if self.rnd.next_boolean() { 1 } else { -1 };
                    let mut bx = self.bolt_path[self.branch_from as usize];
                    for y in self.branch_from..=self.branch_to {
                        let stepx = if self.rnd.next_double() < 0.75 { dir } else { 0 };
                        bx = 0.max((w as i32 - 1).min(bx + stepx));
                        self.branch_path[y as usize] = bx;
                    }
                }
            }
        }
        // on, off for a moment, on again a little weaker, then it fades
        let age = self.bolt_age;
        let lvl = if age <= 2 { 1.0 } else if age == 3 { 0.12 } else if age <= 5 { 0.8 } else { 0.8 * 0.65f64.powf((age - 5) as f64) };
        if self.bolt_age < 1000 {
            self.bolt_age += 1;
        }
        let pres = 1.0f64.min(self.presence() * 2.5);
        let sky = 0.035 * pres + 0.1 * lvl;
        self.anim_time += 0.004;
        for y in 0..h {
            for x in 0..w {
                let c = self.gradient(0.6 + 0.15 * sin01(x as f64 * 0.05 + y as f64 * 0.1 + self.anim_time));
                set2(&mut self.pix, w, x, y, c, sky);
            }
        }
        if lvl < 0.02 {
            return;
        }
        let tint = self.bolt_tint;
        let core = pack(mix_white([(tint >> 16) & 255, (tint >> 8) & 255, tint & 255], 0.65));
        if h == 1 {
            for x in self.bolt_start..self.bolt_end.min(w) {
                let edge = 1.0f64.min(((x - self.bolt_start + 1).min(self.bolt_end - x)) as f64 / 3.0); // soft ends
                add2(&mut self.pix, w, h, x as i64, 0, core, lvl * self.bolt_jag[x] as f64 * edge);
            }
        } else {
            for y in 0..h.min(self.bolt_path.len()) {
                let bx = self.bolt_path[y] as i64;
                add2(&mut self.pix, w, h, bx, y as i64, core, lvl);
                add2(&mut self.pix, w, h, bx - 1, y as i64, tint, lvl * 0.25);
                add2(&mut self.pix, w, h, bx + 1, y as i64, tint, lvl * 0.25);
            }
            if self.branch_from >= 0 {
                let mut y = self.branch_from;
                while y <= self.branch_to && y < h as i32 {
                    add2(&mut self.pix, w, h, self.branch_path[y as usize] as i64, y as i64, core, lvl * 0.6);
                    y += 1;
                }
            }
        }
    }

    /// Confetti: every hit scatters dots of colour all over the light, more on stronger bass; they fade out quickly.
    fn confetti_2d(&mut self) {
        let cells = self.grid_w * self.grid_h;
        self.fade_canvas(0.92);
        let rate = (if self.beat { 0.05 + 0.1 * self.bass } else { 0.0 }) + (if self.onset { 0.03 } else { 0.0 })
            + self.high * self.high * 0.012 + 0.002 * self.vol;
        let births = if self.silent { 0 } else { ((cells / 2 + 1) as i64).min((rate * cells as f64 + self.rnd.next_double()).floor() as i64) };
        for _ in 0..births {
            let at = self.rnd.next_int(cells as i32) as usize;
            let gp = self.rnd.next_double();
            let c = self.gradient(gp);
            let v = 0.7 + 0.3 * self.rnd.next_double();
            self.canvas[at * 3] = (c[0] as f64 * v) as f32;
            self.canvas[at * 3 + 1] = (c[1] as f64 * v) as f32;
            self.canvas[at * 3 + 2] = (c[2] as f64 * v) as f32;
        }
        self.canvas_to_pix();
    }

    /// Ocean waves: calm waves of colour roll across, crossing each other; the crests turn to white foam on the bass.
    fn ocean_2d(&mut self) {
        let (w, h) = (self.grid_w, self.grid_h);
        self.ocean_t += 0.006 + 0.012 * self.mid + 0.01 * self.bass;
        let pres = 1.0f64.min(self.presence() * 1.8);
        let unit = self.grid_unit() * if h == 1 { 2.0f64.max(w as f64 / 25.0) } else { 2.0 };
        let foam_at = 0.55 - 0.3 * self.bass;
        let ot = self.ocean_t;
        for y in 0..h {
            for x in 0..w {
                let (u, q) = (x as f64 * unit, y as f64 * unit);
                let a = (u * 2.1 + q * 0.9 - ot).sin();
                let b = (u * 3.7 - q * 1.6 + ot * 1.4 + 1.3).sin();
                let c = (u * 1.1 + q * 2.4 - ot * 0.6 + 2.1).sin();
                let s = a * 0.5 + b * 0.3 + c * 0.2; // -1..1
                let lift = s * 0.5 + 0.5;
                let col = self.gradient(0.15 + 0.35 * lift + ot * 0.01);
                let foam = 0.0f64.max(1.0f64.min((s - foam_at) / 0.45));
                set2(&mut self.pix, w, x, y, mix_white(col, foam * 0.7), pres * (0.3 + 0.45 * lift + 0.25 * foam));
            }
        }
    }

    /// DNA helix: two strands of different colours twist around each other, half a turn per beat; each beat makes them glow.
    fn dna_2d(&mut self) {
        let (w, h) = (self.grid_w, self.grid_h);
        self.dna_t += if self.bpm_sure { 0.5 / 10.0f64.max(self.beat_interval) } else { 0.015 + 0.03 * self.mid };
        let step = if self.bpm_sure { self.bpm_tick } else { self.beat };
        self.dna_pulse = if step && !self.silent { 1.0 } else { self.dna_pulse * 0.9 };
        let pres = 1.0f64.min(self.presence() * 2.0);
        let glow = pres * (0.65 + 0.35 * self.dna_pulse);
        let (ca, cb) = (self.gradient(0.0), self.gradient(0.5));
        if h == 1 {
            let turns = 2.0f64.max(w as f64 / 25.0); // twists along the strip
            for x in 0..w {
                let ph = 2.0 * PI * (x as f64 * turns / 1.max(w as i64 - 1) as f64 - self.dna_t);
                let s = ph.sin();
                let va = 0.0f64.max(s).powf(0.7);
                let vb = 0.0f64.max(-s).powf(0.7);
                let rung = if s.abs() < 0.25 { 0.25 } else { 0.0 }; // where the strands cross, a faint rung of both
                for ch in 0..3 {
                    self.pix[x * 3 + ch] = 255.0f64.min((ca[ch] as f64 * (va + rung) + cb[ch] as f64 * (vb + rung)) * glow) as f32;
                }
            }
            return;
        }
        let cy = (h as f64 - 1.0) / 2.0;
        let amp = (h as f64 - 1.0) / 2.0 * 0.85;
        let turns = 1.0f64.max(w as f64 / 11.0);
        for x in 0..w {
            let ph = 2.0 * PI * (x as f64 * turns / 1.max(w) as f64 - self.dna_t);
            let ya = cy + amp * ph.sin();
            let yb = cy - amp * ph.sin();
            let front = ph.cos(); // > 0: strand A is in front
            let (da, db) = (0.55 + 0.45 * front, 0.55 - 0.45 * front);
            for y in 0..h {
                let yf = y as f64;
                let a = 0.0f64.max(1.0 - (yf - ya).abs() / 1.3) * da;
                let b = 0.0f64.max(1.0 - (yf - yb).abs() / 1.3) * db;
                let between = x % 2 == 0 && yf > ya.min(yb) + 0.5 && yf < ya.max(yb) - 0.5;
                let r = if between { 0.12 } else { 0.0 };
                for ch in 0..3 {
                    self.pix[(y * w + x) * 3 + ch] = 255.0f64.min((ca[ch] as f64 * (a + r) + cb[ch] as f64 * (b + r)) * glow) as f32;
                }
            }
        }
    }

    /// Tunnel: rings rush outwards from the centre, one per beat, as if flying through a tunnel. On a grid they are squares, not circles.
    fn tunnel_2d(&mut self) {
        let (w, h) = (self.grid_w, self.grid_h);
        let (cx, cy) = ((w as f64 - 1.0) / 2.0, (h as f64 - 1.0) / 2.0);
        let rings = if h == 1 { 3.0f64.max(w as f64 / 24.0) } else { 3.0 };
        self.tunnel_pos += if self.bpm_sure { 1.0 / 10.0f64.max(self.beat_interval) } else { 0.02 + 0.04 * self.bass };
        let step = if self.bpm_sure { self.bpm_tick } else { self.beat };
        self.tunnel_pulse = if step && !self.silent { 1.0 } else { self.tunnel_pulse * 0.88 };
        let pres = 1.0f64.min(self.presence() * 2.0);
        for y in 0..h {
            for x in 0..w {
                let dx = if cx > 0.0 { (x as f64 - cx).abs() / cx } else { 0.0 };
                let dy = if cy > 0.0 { (y as f64 - cy).abs() / cy } else { 0.0 };
                let d = dx.max(dy);
                let t = d * rings - self.tunnel_pos;
                let band = sin01(t).powf(3.0);
                let c = self.gradient(t.floor() / 6.0);
                let v = pres * (0.06 + 0.94 * band) * (0.6 + 0.4 * self.tunnel_pulse * (1.0 - d * 0.5));
                set2(&mut self.pix, w, x, y, c, v);
            }
        }
    }

    fn write_dots(&self, out: &mut [u8], cells: usize, n: usize, dots: i32) {
        for i in cells..n {
            let v = if ((i - cells) as i32) < dots { (255.0 * self.dot_level) as f32 } else { 0.0 };
            out[i * 3] = to_byte(v * ((self.dot_rgb >> 16) & 255) as f32 / 255.0);
            out[i * 3 + 1] = to_byte(v * ((self.dot_rgb >> 8) & 255) as f32 / 255.0);
            out[i * 3 + 2] = to_byte(v * (self.dot_rgb & 255) as f32 / 255.0);
        }
    }

    // ================================================================== word clock: only the time, everything on the drop

    /// "Only the time" on the Italian 11x10 word clock: the effect shows only on the letters of the current time
    /// (always faintly lit while music plays) and on its minute dots. On a drop or a comeback, depending on
    /// clock_drop: nothing, the whole clock lights up for a few seconds, or the effect shows on the whole clock for 5 s.
    fn time_only(&mut self, out: &mut [u8], n: usize, w: usize, h: usize) {
        self.setup_words(w, w * h);
        let (hh, mm) = self.now();
        let minute_of_day = hh * 60 + mm;
        if minute_of_day != self.time_mask_minute {
            self.time_mask_minute = minute_of_day;
            self.time_mask = [false; 110];
            let (words, d) = italian_time_words(hh, mm);
            for wd in words {
                for &cell in &self.word_cells[wd] {
                    self.time_mask[cell] = true;
                }
            }
            self.time_mask_dots = d;
        }
        let cells = w * h;
        let mut clock_px = std::mem::take(&mut self.clock_px);
        if clock_px.len() != cells * 3 {
            clock_px = vec![0.0; cells * 3];
        }
        let glow = 0.12 * 1.0f64.min(self.presence() * 3.0);
        let base = self.gradient(0.3);
        let mode = self.t.clock_drop;
        if self.lift_now && mode == CLOCK_DROP_SHOW {
            self.show_age = 0;
            self.show_beat_frame = self.frame;
        }
        if self.lift_now && mode == CLOCK_DROP_EFFECT {
            self.unmask_left = UNMASK_FRAMES;
        }
        if mode != CLOCK_DROP_SHOW {
            self.show_age = -1;
        }
        if mode != CLOCK_DROP_EFFECT || self.silent {
            self.unmask_left = 0;
        }
        // how open the mask is: 0 only the time, 1 the effect everywhere
        let open = if self.unmask_left <= 0 {
            0.0f32
        } else {
            1.0f32.min((UNMASK_FRAMES - self.unmask_left + 1).min(self.unmask_left) as f32 / UNMASK_FADE as f32)
        };
        if self.unmask_left > 0 {
            self.unmask_left -= 1;
        }
        let (mut r, mut g, mut b) = (0i64, 0i64, 0i64);
        let mut lit = 0i32;
        for i in 0..cells {
            for ch in 0..3 {
                let raw = out[i * 3 + ch] as f32;
                let masked = if self.time_mask[i] { raw.max((base[ch] as f64 * glow) as f32) } else { 0.0 };
                clock_px[i * 3 + ch] = masked + (raw - masked) * open;
            }
            if self.time_mask[i] {
                r += clock_px[i * 3] as i64;
                g += clock_px[i * 3 + 1] as i64;
                b += clock_px[i * 3 + 2] as i64;
                lit += 1;
            }
        }
        // the minute dots of the time, in the average colour of the time letters
        let k = 1.4 / lit.max(1) as f64;
        self.dot_level = 1.0;
        self.dot_rgb = (255.min((r as f64 * k) as i32) << 16) | (255.min((g as f64 * k) as i32) << 8) | 255.min((b as f64 * k) as i32);
        let mut dots = self.time_mask_dots;
        if open > 0.5 {
            // effect everywhere: all the minute dots, in the effect's own colour for them
            dots = (n - cells) as i32;
            self.dot_level = 1.0;
            let c = cells * 3;
            if n > cells {
                self.dot_rgb = ((out[c] as i32) << 16) | ((out[c + 1] as i32) << 8) | out[c + 2] as i32;
            }
        }
        if self.show_age >= 0 {
            let step = if self.bpm_sure { self.bpm_tick } else { self.beat };
            let idx = if self.bpm_sure { self.bpm_index } else { self.beat_count as i64 };
            dots = self.drop_show(&mut clock_px, w, h, step, idx, dots);
        }
        for i in 0..cells * 3 {
            out[i] = to_byte(clock_px[i]);
        }
        self.clock_px = clock_px;
        self.flash_only_time = open == 0.0 && self.show_age < 0;
        self.write_dots(out, cells, n, dots);
    }

    // ================================================================== Words on the beat (made for word clocks)

    /// Splits the light into "words": the real ones on an Italian 11x10 clock, otherwise short runs along each row / the strip.
    fn setup_words(&mut self, w: usize, len: usize) {
        if w as i64 == self.words_w && len as i64 == self.words_len {
            return;
        }
        self.words_w = w as i64;
        self.words_len = len as i64;
        let h = 1.max(len / w);
        self.italian_face = w == 11 && h == 10;
        let mut words: Vec<Vec<usize>> = Vec::new();
        if self.italian_face {
            for wd in IT_WORDS {
                words.push((0..wd[2]).map(|k| wd[1] * w + wd[0] + k).collect());
            }
        } else {
            let mut seq = JRandom::new(w as i64 * 31 + len as i64);
            let run_max: i32 = if h == 1 { 2.max(len as i32 / 12) } else { 5 };
            for r in 0..h {
                let mut x = 0usize;
                while x < w {
                    let run = (w - x).min(((if h == 1 { run_max / 2 } else { 2 }) + seq.next_int(1.max(run_max / 2 + 1))) as usize);
                    words.push((0..run).map(|k| r * w + x + k).collect());
                    x += run + if h == 1 { 0 } else { 1 }; // a dark letter between words on a grid
                }
            }
        }
        self.word_level = vec![0.0; words.len()];
        self.word_hue = vec![0.0; words.len()];
        self.word_cells = words;
        self.letter_spark = vec![0.0; w * h];
    }

    /// Words on the beat: every beat lights two to four words in the gradient, fading over the beat; hi-hats make
    /// single letters sparkle; on a word clock, every two bars the real time flashes in warm white.
    /// Draws w * h pixels into px; returns how many minute dots to light (word clock only).
    fn words_beat(&mut self, px: &mut [f32], w: usize, len: usize) -> i32 {
        self.setup_words(w, len);
        let cells = self.letter_spark.len();
        let step = if self.bpm_sure { self.bpm_tick } else { self.beat };
        let idx = if self.bpm_sure { self.bpm_index } else { self.beat_count as i64 };
        if step && !self.silent {
            let count = 2 + (if self.bass > 0.6 { 1 } else { 0 }) + (if idx % 4 == 0 { 1 } else { 0 });
            let hue = (idx % 8) as f64 / 8.0;
            for _ in 0..count {
                let wd = self.rnd.next_int(self.word_cells.len() as i32) as usize;
                self.word_level[wd] = 1.0;
                self.word_hue[wd] = (hue + self.rnd.next_double() * 0.12) as f32;
            }
            if self.italian_face && idx % 8 == 0 {
                self.time_flash = 1.0;
            }
        }
        if self.lift_now && self.t.clock_drop != CLOCK_DROP_OFF {
            // a drop or comeback: the whole clock lights up, not only some words
            self.show_age = 0;
            self.show_beat_frame = self.frame;
        }
        if self.onset && !self.beat && !self.silent && self.high > 0.4 {
            let at = self.rnd.next_int(cells as i32) as usize;
            self.letter_spark[at] = (0.4 + 0.4 * self.high) as f32;
        }
        let fade = 0.2f64.powf(1.0 / 10.0f64.max(self.beat_interval)) as f32; // a word is mostly faded by the next beat
        let ghost = 0.05 * self.presence(); // all letters faintly visible while music plays
        let base = self.gradient(0.6);
        for i in 0..cells {
            set(px, i, (base[0] as f64 * ghost) as f32, (base[1] as f64 * ghost) as f32, (base[2] as f64 * ghost) as f32);
        }
        for wd in 0..self.word_cells.len() {
            if self.word_level[wd] < 0.01 {
                continue;
            }
            let c = pack(self.gradient(self.word_hue[wd] as f64));
            for &cell in &self.word_cells[wd] {
                add_px(px, cell, c, self.word_level[wd] as f64);
            }
            self.word_level[wd] *= fade;
        }
        let mut dots = 0;
        if self.time_flash > 0.02 {
            let (hh, mm) = self.now();
            let (words, d) = italian_time_words(hh, mm);
            for wd in words {
                for &cell in &self.word_cells[wd] {
                    add_px(px, cell, 0xFFE6C8, self.time_flash);
                }
            }
            dots = d;
            self.time_flash *= 0.94; // stays readable for about a second
        }
        for i in 0..cells {
            if self.letter_spark[i] < 0.02 {
                continue;
            }
            add_px(px, i, 0xFFFFFF, self.letter_spark[i] as f64);
            self.letter_spark[i] *= 0.8;
        }
        self.dot_level = self.time_flash;
        self.dot_rgb = 0xFFE6C8;
        if self.show_age >= 0 {
            dots = self.drop_show(px, w, len / 1.max(w), step, idx, dots);
        }
        dots
    }

    /// The drop on a word clock: every letter lights up in a rainbow wave that flows diagonally, the whole face
    /// pumps on every beat with a white ring spreading from the centre, the minute dots join in; after about four
    /// seconds it fades back into the words and the real time flashes.
    fn drop_show(&mut self, px: &mut [f32], w: usize, h: usize, step: bool, idx: i64, mut dots: i32) -> i32 {
        if self.silent {
            self.show_age = -1;
            return dots;
        }
        if step {
            self.show_beat_frame = self.frame;
        }
        let mut level = if self.show_age < SHOW_FULL { 1.0 } else { 1.0 - (self.show_age - SHOW_FULL) as f64 / SHOW_FADE as f64 };
        level = level * level * (3.0 - 2.0 * level); // smooth fade
        let ph = 1.0f64.min((self.frame - self.show_beat_frame) as f64 / 10.0f64.max(self.beat_interval));
        let pump = 0.55 + 0.45 * (1.0 - ph).powf(1.5); // the whole face hits on each beat
        let ring = ph * 1.4; // white ring radius, centre to corners per beat
        let (cx, cy) = ((w as f64 - 1.0) / 2.0, (h as f64 - 1.0) / 2.0);
        let max_r = cx.hypot(cy) + 1e-6;
        let shift = self.show_age as f64 * 0.012 + (idx % 8) as f64 / 8.0;
        for y in 0..h {
            for x in 0..w {
                let i = y * w + x;
                let c = self.gradient(frac((x + y) as f64 / (w + h) as f64 * 0.9 + shift));
                let r = (x as f64 - cx).hypot(y as f64 - cy) / max_r;
                let white = if self.show_age < 6 {
                    1.0 - self.show_age as f64 / 6.0
                } else {
                    0.0f64.max(1.0 - (r - ring).abs() * 4.0) * 0.7 * (1.0 - ph)
                };
                for ch in 0..3 {
                    let show = (c[ch] as f64 + (255 - c[ch]) as f64 * white) * pump;
                    px[i * 3 + ch] = 255.0f64.min(px[i * 3 + ch] as f64 * (1.0 - level) + show * level) as f32;
                }
            }
        }
        if self.italian_face {
            // the minute dots join in, in the colour of their corner
            dots = 4;
            self.dot_level = self.dot_level.max(level * pump);
            self.dot_rgb = pack(self.gradient(frac(shift + 0.45)));
        }
        self.show_age += 1;
        if self.show_age >= SHOW_FULL + SHOW_FADE {
            self.show_age = -1;
            if self.italian_face {
                self.time_flash = 1.0; // back to the words, starting with the real time
            }
        }
        dots
    }

    fn spawn2(&mut self, x: f64, y: f64, vx: f64, vy: f64, rgb: i32, fade: f64, rocket: bool) {
        if self.q_count >= MAX_Q {
            return;
        }
        let q = self.q_count;
        self.q_x[q] = x;
        self.q_y[q] = y;
        self.q_vx[q] = vx;
        self.q_vy[q] = vy;
        self.q_color[q] = rgb;
        self.q_life[q] = 1.0;
        self.q_fade[q] = fade;
        self.q_rocket[q] = rocket;
        self.q_count += 1;
    }

    /// Removes particles that faded out or left the grid (with a margin of m pixels).
    fn compact2(&mut self, m: f64) {
        let mut alive = 0;
        let (gw, gh) = (self.grid_w as f64, self.grid_h as f64);
        for k in 0..self.q_count {
            if self.q_life[k] > 0.0 && self.q_x[k] > -m && self.q_x[k] < gw - 1.0 + m && self.q_y[k] > -m - 2.0 && self.q_y[k] < gh - 1.0 + m {
                self.q_x[alive] = self.q_x[k];
                self.q_y[alive] = self.q_y[k];
                self.q_vx[alive] = self.q_vx[k];
                self.q_vy[alive] = self.q_vy[k];
                self.q_color[alive] = self.q_color[k];
                self.q_life[alive] = self.q_life[k];
                self.q_fade[alive] = self.q_fade[k];
                self.q_rocket[alive] = self.q_rocket[k];
                alive += 1;
            }
        }
        self.q_count = alive;
    }

    fn fade_canvas(&mut self, f: f64) {
        let f = f as f32;
        for v in self.canvas.iter_mut() {
            *v *= f;
        }
    }

    fn canvas_to_pix(&mut self) {
        self.pix.copy_from_slice(&self.canvas);
    }

    /// Comets: every hit shoots a comet diagonally across the grid with a fading tail; louder is faster.
    fn comets_2d(&mut self) {
        let (w, h) = (self.grid_w, self.grid_h);
        if self.onset && !self.silent && self.q_count < 8 {
            let gpos = if self.beat { (self.beat_count % 6) as f64 / 6.0 } else { 0.5 + self.rnd.next_double() * 0.5 };
            let c = self.gradient(gpos);
            let sp = 0.2 + 0.35 * self.bass.max(self.vol);
            let a = (20.0 + self.rnd.next_double() * 50.0).to_radians();
            let from_right = self.rnd.next_boolean();
            let vx = a.cos() * sp * if from_right { -1.0 } else { 1.0 };
            let vy = a.sin() * sp;
            let (x, y) = if self.rnd.next_boolean() {
                (self.rnd.next_double() * (w as f64 - 1.0), -0.5) // from the top edge
            } else {
                let x = if from_right { w as f64 - 0.5 } else { -0.5 };
                (x, self.rnd.next_double() * h as f64 * 0.6) // from a side
            };
            self.spawn2(x, y, vx, vy, pack(c), 0.004, false);
        }
        self.fade_canvas(0.78 + 0.1 * (1.0 - self.bass));
        for k in 0..self.q_count {
            self.q_x[k] += self.q_vx[k];
            self.q_y[k] += self.q_vy[k];
            self.q_life[k] -= self.q_fade[k];
        }
        self.compact2(1.5);
        for k in 0..self.q_count {
            dot2(&mut self.canvas, w, h, self.q_x[k], self.q_y[k], self.q_color[k], 1.0);
            if self.rnd.next_double() < 0.2 {
                let back = 2.0 + self.rnd.next_double() * 3.0;
                let bx = round(self.q_x[k] - self.q_vx[k] * back * 3.0);
                let by = round(self.q_y[k] - self.q_vy[k] * back * 3.0);
                add2(&mut self.canvas, w, h, bx, by, 0xFFFFFF, 0.25);
            }
        }
        self.canvas_to_pix();
        for k in 0..self.q_count {
            dot2(&mut self.pix, w, h, self.q_x[k], self.q_y[k], 0xFFFFFF, 0.35); // white-hot head
        }
    }

    /// Fireworks: each bass hit launches a rocket from the bottom; at the top it bursts into a circle of sparks that fall.
    fn fireworks_2d(&mut self) {
        let (w, h) = (self.grid_w, self.grid_h);
        let g = 0.15; // fast rocket: it bursts ~150 ms after the hit, so the burst still feels on the beat
        if self.beat && !self.silent && self.q_count < MAX_Q - 24 {
            let x = 1.0 + self.rnd.next_double() * 0.max(w as i64 - 3) as f64;
            let burst_row = h as f64 * (0.1 + 0.45 * (1.0 - self.bass.max(self.rnd.next_double() * 0.6)));
            let vy = -(2.0 * g * 1.0f64.max((h as f64 - 1.0) - burst_row)).sqrt();
            let vx = (self.rnd.next_double() - 0.5) * 0.04;
            self.spawn2(x, h as f64 - 1.0, vx, vy, 0xFFE0B0, 0.004, true);
        }
        if self.onset && !self.beat && !self.silent && self.high > 0.5 && self.rnd.next_double() < 0.3 {
            // crackle on the hi-hats
            let x = self.rnd.next_int(w as i32);
            let y = self.rnd.next_int(1.max(h as i32 * 2 / 3));
            self.spawn2(x as f64, y as f64, 0.0, 0.0, 0xFFFFFF, 0.15, false);
        }
        let born = self.q_count;
        for k in 0..born {
            if self.q_rocket[k] {
                self.q_vy[k] += g;
                if self.q_vy[k] >= -0.1 {
                    let sparks = 12 + self.rnd.next_int(8);
                    let hue = self.rnd.next_double();
                    let power = 0.7 + 0.6 * self.bass;
                    for _ in 0..sparks {
                        let a = self.rnd.next_double() * 2.0 * PI;
                        let sp = (0.12 + self.rnd.next_double() * 0.25) * power;
                        let gp = hue + self.rnd.next_double() * 0.15;
                        let c = pack(self.gradient(gp));
                        let fade = 0.025 + self.rnd.next_double() * 0.02;
                        self.spawn2(self.q_x[k], self.q_y[k], a.cos() * sp, a.sin() * sp - 0.04, c, fade, false);
                    }
                    self.q_life[k] = 0.0;
                }
            } else {
                self.q_vx[k] *= 0.94;
                self.q_vy[k] = self.q_vy[k] * 0.94 + 0.006;
            }
            self.q_x[k] += self.q_vx[k];
            self.q_y[k] += self.q_vy[k];
            self.q_life[k] -= self.q_fade[k];
        }
        self.compact2(1.0);
        self.fade_canvas(0.72);
        for k in 0..self.q_count {
            let v = if self.q_rocket[k] { 0.9 } else { self.q_life[k] * self.q_life[k] };
            dot2(&mut self.canvas, w, h, self.q_x[k], self.q_y[k], self.q_color[k], v);
        }
        self.canvas_to_pix();
    }

    /// Rain: drops fall down the grid, more on the hits; bass drops, mid drops and high drops have their own colour.
    fn rain_2d(&mut self) {
        let (w, h) = (self.grid_w, self.grid_h);
        let rate = self.high * self.high * 0.25 + (if self.onset { 0.6 } else { 0.0 }) + (if self.beat { 1.0 + self.bass * 2.0 } else { 0.0 });
        let births = if self.silent { 0 } else { (rate + self.rnd.next_double()).floor() as i32 };
        for k in 0..births {
            let which = if self.beat && k == 0 { 0.0 } else if self.high > self.mid { 0.999 } else { 0.5 };
            let x = self.rnd.next_int(w as i32);
            let vy = 0.2 + 0.2 * self.rnd.next_double() + 0.2 * self.vol;
            let gp = which + self.rnd.next_double() * 0.08;
            let c = pack(self.gradient(gp));
            self.spawn2(x as f64, -0.5, 0.0, vy, c, 0.0, false);
        }
        self.fade_canvas(0.7);
        for k in 0..self.q_count {
            self.q_vy[k] += 0.01;
            self.q_y[k] += self.q_vy[k];
            if self.q_y[k] >= h as f64 - 1.0 {
                // splash on the bottom row
                let x = round(self.q_x[k]);
                let (c, y) = (self.q_color[k], h as i64 - 1);
                add2(&mut self.canvas, w, h, x, y, c, 1.0);
                add2(&mut self.canvas, w, h, x - 1, y, c, 0.45);
                add2(&mut self.canvas, w, h, x + 1, y, c, 0.45);
                self.q_life[k] = 0.0;
            }
        }
        self.compact2(1.0);
        for k in 0..self.q_count {
            dot2(&mut self.canvas, w, h, self.q_x[k], self.q_y[k], self.q_color[k], 1.0);
        }
        self.canvas_to_pix();
    }

    /// Fire: flames rise from the bottom row and flicker; the bass feeds them and makes them taller.
    fn fire_2d(&mut self) {
        let (w, h) = (self.grid_w, self.grid_h);
        let cool = 0.14 + 0.2 * (1.0 - self.bass); // calm parts: short flames, heavy bass: they reach the top
        for y in 0..h.saturating_sub(1) {
            // top first, so the rows below are still last frame's
            for x in 0..w {
                let below = (y + 1) * w;
                let hb = &self.heat2;
                let sum = hb[below + x] * 2.0 + hb[below + x.saturating_sub(1)] + hb[below + (w - 1).min(x + 1)]
                    + if y + 2 < h { hb[(y + 2) * w + x] } else { hb[below + x] };
                let r = (self.rnd.next_double() * cool) as f32;
                self.heat2[y * w + x] = 0.0f32.max(sum / 5.0 * 0.95 - r);
            }
        }
        let p = self.presence();
        for x in 0..w {
            let at = (h - 1) * w + x;
            self.heat2[at] = if self.silent {
                self.heat2[at] * 0.8
            } else {
                let r1 = self.rnd.next_double();
                let r2 = self.rnd.next_double();
                1.5f64.min(p * (0.45 + 0.55 * r1) + self.bass * 0.7 * r2 + if self.beat { 0.4 } else { 0.0 }) as f32
            };
        }
        for y in 0..h {
            for x in 0..w {
                let hv = self.heat2[y * w + x];
                let sat = 0.0f32.max(1.0f32.min(1.0 - (hv - 1.0) * 2.0)) as f64;
                let c = hsv((1.0f32.min(hv * hv) * 36.0) as f64, sat, 1.0f64.min(hv as f64 * 1.8));
                set2(&mut self.pix, w, x, y, c, 1.0);
            }
        }
    }

    /// Starry sky: a dim night in the gradient with stars all over the grid that light up on the highs.
    fn stars_2d(&mut self) {
        let (w, h) = (self.grid_w, self.grid_h);
        let cells = w * h;
        let births = if self.silent {
            0
        } else {
            ((0.002 + self.high * self.high * 0.02 + if self.onset { 0.025 } else { 0.0 }) * cells as f64 + self.rnd.next_double()).floor() as i32
        };
        for _ in 0..births {
            let at = self.rnd.next_int(cells as i32) as usize;
            if self.star2[at] < 0.3 {
                self.star2[at] = (0.8 + 0.2 * self.rnd.next_double()) as f32;
                self.star_hue2[at] = self.rnd.next_double() as f32;
            }
        }
        let night = 0.12 * self.presence();
        for y in 0..h {
            for x in 0..w {
                let i = y * w + x;
                let bg = self.gradient((x + y) as f64 / 1.max(w + h - 2) as f64 * 0.5 + self.anim_time * 0.02);
                let tw = self.star2[i] as f64 * (0.75 + 0.25 * (self.frame as f64 * 0.4 + i as f64).sin());
                let sc = self.gradient(self.star_hue2[i] as f64);
                for ch in 0..3 {
                    self.pix[i * 3 + ch] = (bg[ch] as f64 * night + (255.0 * 0.6 + sc[ch] as f64 * 0.4) * tw) as f32;
                }
                self.star2[i] *= 0.95;
            }
        }
        self.anim_time += 0.02;
    }

    /// Ripples: every beat drops a ring that spreads over the grid; the first beat of the bar from the centre, the others anywhere.
    fn ripples_2d(&mut self) {
        let (w, h) = (self.grid_w, self.grid_h);
        let step = if self.bpm_sure { self.bpm_tick } else { self.beat };
        if step && !self.silent {
            let idx = if self.bpm_sure { self.bpm_index } else { self.beat_count as i64 };
            let centre = idx % 4 == 0;
            let n = self.ring2_next;
            self.ring2_x[n] = if centre { (w as f64 - 1.0) / 2.0 } else { self.rnd.next_double() * (w as f64 - 1.0) };
            self.ring2_y[n] = if centre { (h as f64 - 1.0) / 2.0 } else { self.rnd.next_double() * (h as f64 - 1.0) };
            self.ring2_r[n] = 0.0;
            self.ring2_amp[n] = 0.7 + 0.3 * self.bass;
            self.ring2_col[n] = (idx % 6) as f64 / 6.0;
            self.ring2_next = (n + 1) % self.ring2_x.len();
        }
        let reach = (w as f64).hypot(h as f64);
        let speed = if self.bpm_sure && self.beat_interval > 0.0 { reach * 0.6 / 15.0f64.max(self.beat_interval * 1.6) } else { 0.2 };
        let width = 0.9 + 0.8 * self.mid;
        let base = 0.08 * self.presence();
        let bg = self.gradient(0.75);
        for i in 0..w * h {
            set(&mut self.pix, i, (bg[0] as f64 * base) as f32, (bg[1] as f64 * base) as f32, (bg[2] as f64 * base) as f32);
        }
        for r in 0..self.ring2_x.len() {
            if self.ring2_amp[r] <= 0.01 {
                continue;
            }
            let c = pack(self.gradient(self.ring2_col[r]));
            for y in 0..h {
                for x in 0..w {
                    let d = ((x as f64 - self.ring2_x[r]).hypot(y as f64 - self.ring2_y[r]) - self.ring2_r[r]).abs() / width;
                    if d < 1.0 {
                        add2(&mut self.pix, w, h, x as i64, y as i64, c, self.ring2_amp[r] * (1.0 - d * d));
                    }
                }
            }
            self.ring2_r[r] += speed;
            self.ring2_amp[r] *= 0.97;
            if self.ring2_r[r] > reach + width {
                self.ring2_amp[r] = 0.0;
            }
        }
    }

    /// Water: drops fall on the surface on the hits and the waves spread, bounce off the edges and cross each other.
    fn water_2d(&mut self) {
        let (w, h) = (self.grid_w, self.grid_h);
        if !self.silent && (self.beat || (self.onset && self.rnd.next_double() < 0.5)) {
            let at = self.rnd.next_int((w * h) as i32) as usize;
            self.wave2_a[at] += 1.2 + 1.5 * self.bass;
        }
        if !self.silent && self.rnd.next_double() < self.high * 0.15 {
            let at = self.rnd.next_int((w * h) as i32) as usize;
            self.wave2_a[at] += 0.5; // light drizzle on the highs
        }
        let at = |g: &[f64], x: i64, y: i64| if x < 0 || y < 0 || x >= w as i64 || y >= h as i64 { 0.0 } else { g[y as usize * w + x as usize] };
        for y in 0..h as i64 {
            for x in 0..w as i64 {
                let i = y as usize * w + x as usize;
                // 4 sides + 4 corners (corners help against the chequerboard you get on small grids)
                let a = &self.wave2_a;
                let side = at(a, x - 1, y) + at(a, x + 1, y) + at(a, x, y - 1) + at(a, x, y + 1);
                let corner = at(a, x - 1, y - 1) + at(a, x + 1, y - 1) + at(a, x - 1, y + 1) + at(a, x + 1, y + 1);
                self.wave2_b[i] = (side * 0.35 + corner * 0.15 - self.wave2_b[i]) * 0.94;
            }
        }
        std::mem::swap(&mut self.wave2_a, &mut self.wave2_b);
        let base = 0.18 * self.presence();
        self.anim_time += 0.01;
        for y in 0..h {
            for x in 0..w {
                let v = self.wave2_a[y * w + x];
                let lift = 1.0f64.min(v.abs() * 1.6);
                let c = self.gradient(0.5 + (x + y) as f64 / 1.max(w + h - 2) as f64 * 0.3 + v * 0.15 + self.anim_time * 0.02);
                set2(&mut self.pix, w, x, y, c, 1.0f64.min(base + lift * 0.9));
            }
        }
    }

    /// Lava lamp: four soft blobs float around and melt into each other; they grow with the bass and move faster with the mids.
    fn lava_2d(&mut self) {
        let (w, h) = (self.grid_w, self.grid_h);
        self.blob_size += ((1.4 + 1.6 * self.bass) - self.blob_size) * 0.1;
        let speed = 0.02 + 0.08 * self.mid;
        let (wm, hm) = (w as f64 - 1.0, h as f64 - 1.0);
        for b in 0..self.blob_x.len() {
            self.blob_x[b] += self.blob_vx[b] * speed;
            self.blob_y[b] += self.blob_vy[b] * speed;
            if self.blob_x[b] < 0.0 || self.blob_x[b] > wm {
                self.blob_vx[b] = -self.blob_vx[b];
                self.blob_x[b] = 0.0f64.max(wm.min(self.blob_x[b]));
            }
            if self.blob_y[b] < 0.0 || self.blob_y[b] > hm {
                self.blob_vy[b] = -self.blob_vy[b];
                self.blob_y[b] = 0.0f64.max(hm.min(self.blob_y[b]));
            }
        }
        self.anim_time += 0.003;
        let pres = 1.0f64.min(self.presence() * 1.8);
        let r2 = self.blob_size * self.blob_size;
        let nb = self.blob_x.len();
        for y in 0..h {
            for x in 0..w {
                let (mut field, mut hue) = (0.0, 0.0);
                for b in 0..nb {
                    let dx = x as f64 - self.blob_x[b];
                    let dy = y as f64 - self.blob_y[b];
                    let f = r2 / (dx * dx + dy * dy + 0.6);
                    field += f;
                    hue += f * b as f64 / nb as f64;
                }
                let mut v = 0.0f64.max(1.0f64.min((field - 0.5) / 0.8));
                v = v * v * (3.0 - 2.0 * v);
                let c = self.gradient(hue / 1e-6f64.max(field) + self.anim_time);
                set2(&mut self.pix, w, x, y, c, pres * (0.05 + 0.95 * v));
            }
        }
    }

    /// Kaleidoscope: a pattern mirrored 8 ways around the centre that spins with the mids and turns around on strong beats.
    fn kaleido_2d(&mut self) {
        let (w, h) = (self.grid_w, self.grid_h);
        if self.beat && self.bass > 0.7 && self.rnd.next_double() < 0.35 {
            self.kaleido_dir = -self.kaleido_dir;
        }
        self.kaleido_speed += ((0.002 + 0.02 * self.mid) * self.kaleido_dir - self.kaleido_speed) * 0.15;
        self.kaleido_pos += self.kaleido_speed;
        let pres = 1.0f64.min(self.presence() * 1.8);
        let (cx, cy) = ((w as f64 - 1.0) / 2.0, (h as f64 - 1.0) / 2.0);
        let slice = PI / 4.0;
        for y in 0..h {
            for x in 0..w {
                let (dx, dy) = (x as f64 - cx, y as f64 - cy);
                let rad = dx.hypot(dy);
                // angle folded into one of 8 mirrored slices, turning with kaleido_pos
                let ang = ((dy.atan2(dx) + self.kaleido_pos * 2.0 * PI) % slice + slice) % slice;
                let fold = ang.min(slice - ang) / slice * 2.0; // 0 on the slice edges, 1 in the middle
                let t = sin01(rad * 0.2 - self.kaleido_pos * 3.0 + fold * 0.3);
                let v = pres * (0.35 + 0.65 * (self.bass * 0.7).max(t));
                let c = self.gradient(t * 0.4 + fold * 0.12 + self.kaleido_pos);
                set2(&mut self.pix, w, x, y, c, v);
            }
        }
    }

    /// Heartbeat: a heart in the middle of the grid that beats twice on every beat, like a real one.
    fn heart_2d(&mut self) {
        let (w, h) = (self.grid_w, self.grid_h);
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
        let pres = 1.0f64.min(self.presence() * 3.0);
        let v = self.heart_a.max(self.heart_b) * pres;
        let size = (w as f64 / 2.4).min(h as f64 / 2.3) * (0.78 + 0.25 * v);
        let (cx, cy) = ((w as f64 - 1.0) / 2.0, (h as f64 - 1.0) / 2.0 + size * 0.1);
        let (c, glow) = (self.gradient(0.0), self.gradient(0.3));
        for y in 0..h {
            for x in 0..w {
                let mut inside = 0; // 3x3 samples per pixel for smooth edges
                for sy in 0..3 {
                    for sx in 0..3 {
                        let xx = (x as f64 - 1.0 / 3.0 + sx as f64 / 3.0 - cx) / size;
                        let yy = -(y as f64 - 1.0 / 3.0 + sy as f64 / 3.0 - cy) / size;
                        let q = xx * xx + yy * yy - 1.0;
                        if q * q * q - xx * xx * yy * yy * yy <= 0.0 {
                            inside += 1;
                        }
                    }
                }
                let cover = inside as f64 / 9.0;
                let lvl = cover * (0.18 * pres + 0.82 * v);
                let edge = 1.0 - cover;
                let mix = |j: usize| (c[j] as f64 * (1.0 - edge * 0.5) + glow[j] as f64 * edge * 0.5) as i32;
                set2(&mut self.pix, w, x, y, [mix(0), mix(1), mix(2)], lvl);
            }
        }
    }

    /// Sweep: a bright band crosses the grid once per beat, back and forth; every bar it switches between across and down.
    fn sweep_2d(&mut self) {
        let (w, h) = (self.grid_w, self.grid_h);
        let ph = if self.bpm_sure {
            self.bpm_phase
        } else {
            1.0f64.min((self.frame - self.last_beat_frame) as f64 / 10.0f64.max(self.beat_interval))
        };
        let idx = if self.bpm_sure { self.bpm_index } else { self.beat_count as i64 };
        let eased = 0.5 - 0.5 * (PI * ph).cos();
        let at = if idx % 2 == 0 { eased } else { 1.0 - eased };
        let down = (idx / 4) % 2 == 1;
        let len = if down { h } else { w };
        let width = (1.5 / len as f64).max(0.22);
        let c = self.gradient(((idx / 2) % 6) as f64 / 6.0);
        let pres = 1.0f64.min(self.presence() * 3.0);
        for y in 0..h {
            for x in 0..w {
                let d = (pos(if down { y } else { x }, len) - at).abs() / width;
                let v = if d < 1.0 { (1.0 - d) * (1.0 - d) } else { 0.0 };
                set2(&mut self.pix, w, x, y, c, (v + 0.08) * pres);
            }
        }
    }

    /// VU meter: the grid fills up from the bottom with the volume, green to red, with a peak line that falls back.
    fn vu_2d(&mut self) {
        let (w, h) = (self.grid_w, self.grid_h);
        let level = self.vol * h as f64;
        self.vu_peak = level.max(self.vu_peak - 0.08);
        for y in 0..h {
            let from_bottom = h - 1 - y;
            let d = if h == 1 { 0.0 } else { from_bottom as f64 / (h - 1) as f64 };
            let c = [255.0f64.min(510.0 * d) as i32, 255.0f64.min(510.0 * (1.0 - d)) as i32, 0];
            let lit = 0.0f64.max(1.0f64.min(level - from_bottom as f64));
            let peak = self.vu_peak > 0.5 && from_bottom as i64 == (h as i64 - 1).min(self.vu_peak as i64);
            for x in 0..w {
                set2(&mut self.pix, w, x, y, c, if lit > 0.0 { lit } else if peak { 0.6 } else { 0.0 });
            }
        }
    }

    /// Scroll: a moving picture of the music. Each column is a moment (bass at the bottom, highs at the top) and it flows to the left.
    fn spectrogram_2d(&mut self) {
        let (w, h) = (self.grid_w, self.grid_h);
        self.scroll_acc += 0.04 + 0.03 * self.t.scroll_speed as f64;
        while self.scroll_acc >= 1.0 {
            self.scroll_acc -= 1.0;
            for y in 0..h {
                let row = y * w * 3;
                self.canvas.copy_within(row + 3..row + w * 3, row);
                let last = row + (w - 1) * 3;
                self.canvas[last] = 0.0;
                self.canvas[last + 1] = 0.0;
                self.canvas[last + 2] = 0.0;
            }
        }
        self.fade_canvas(0.99);
        for y in 0..h {
            let f = if h == 1 { 0.0 } else { (h - 1 - y) as f64 / (h - 1) as f64 }; // 0 = bottom row = bass
            let v = 1.0f64.min(self.mel_at(f) * 1.3);
            let c = self.gradient(f * 0.9);
            let i = (y * w + w - 1) * 3;
            for ch in 0..3 {
                self.canvas[i + ch] = self.canvas[i + ch].max((c[ch] as f64 * v) as f32);
            }
        }
        self.canvas_to_pix();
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

fn mix_white(c: [i32; 3], k: f64) -> [i32; 3] {
    let k = 0.0f64.max(1.0f64.min(k));
    [(c[0] as f64 + (255 - c[0]) as f64 * k) as i32, (c[1] as f64 + (255 - c[1]) as f64 * k) as i32, (c[2] as f64 + (255 - c[2]) as f64 * k) as i32]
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

fn add_px(px: &mut [f32], i: usize, rgb: i32, v: f64) {
    px[i * 3] = 255.0f32.min(px[i * 3] + (((rgb >> 16) & 255) as f64 * v) as f32);
    px[i * 3 + 1] = 255.0f32.min(px[i * 3 + 1] + (((rgb >> 8) & 255) as f64 * v) as f32);
    px[i * 3 + 2] = 255.0f32.min(px[i * 3 + 2] + ((rgb & 255) as f64 * v) as f32);
}

/// Adds a colour to one cell of a w x h grid (ignored outside the grid).
fn add2(b: &mut [f32], w: usize, h: usize, x: i64, y: i64, rgb: i32, v: f64) {
    if x < 0 || y < 0 || x >= w as i64 || y >= h as i64 || v <= 0.0 {
        return;
    }
    add_px(b, y as usize * w + x as usize, rgb, v);
}

fn set2(b: &mut [f32], w: usize, x: usize, y: usize, c: [i32; 3], v: f64) {
    let i = (y * w + x) * 3;
    b[i] = (c[0] as f64 * v) as f32;
    b[i + 1] = (c[1] as f64 * v) as f32;
    b[i + 2] = (c[2] as f64 * v) as f32;
}

/// A soft dot at (x, y), spread over the 4 nearest pixels so slow movement stays smooth.
fn dot2(b: &mut [f32], w: usize, h: usize, x: f64, y: f64, rgb: i32, v: f64) {
    let (x0, y0) = (x.floor(), y.floor());
    let (tx, ty) = (x - x0, y - y0);
    let (x0, y0) = (x0 as i64, y0 as i64);
    add2(b, w, h, x0, y0, rgb, v * (1.0 - tx) * (1.0 - ty));
    add2(b, w, h, x0 + 1, y0, rgb, v * tx * (1.0 - ty));
    add2(b, w, h, x0, y0 + 1, rgb, v * (1.0 - tx) * ty);
    add2(b, w, h, x0 + 1, y0 + 1, rgb, v * tx * ty);
}

fn to_byte(v: f32) -> u8 {
    if v <= 0.0 { 0 } else if v >= 255.0 { 255 } else { roundf(v) as u8 }
}

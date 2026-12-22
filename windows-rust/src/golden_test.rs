//! Compares the Rust engine with the Java one, frame by frame, on the same 30 s of audio
//! (dumps made by the Golden.java harness; GOLDEN_DIR points at them).
use crate::analyzer::AudioAnalyzer;
use crate::effects::*;
use crate::jmath::JRandom;
use crate::tuning::Tuning;

fn run(config: u8) {
    let Ok(dir) = std::env::var("GOLDEN_DIR") else { eprintln!("GOLDEN_DIR not set, skipped"); return };
    let data = std::fs::read(format!("{dir}/golden{config}.bin")).unwrap();
    let mut t = Tuning::default();
    if config == 1 {
        t.mirror = false; t.blur = 0; t.additive = false; t.beat_colors = true; t.gradient = 1; t.roll = 3;
        t.bass_db = 3.0; t.treble_db = -2.0; t.gate = 20.0; t.decay = 0.85; t.range_db = 30.0; t.scroll_speed = 5;
        t.clock_time_only = true; t.clock_drop = crate::tuning::CLOCK_DROP_EFFECT;
    }
    // every effect on a strip, then every effect on an 11x10 word clock (+4 minute dots)
    let fxn = COUNT * 2;
    let n = if config == 1 { 37 } else { 60 };
    let mut an = AudioAnalyzer::new(48000);
    let mut fx: Vec<DirectEffects> = (0..fxn).map(|e| DirectEffects::with_random(JRandom::new(42 + e as i64))).collect();
    for f in fx.iter_mut() {
        f.fixed_time = Some((10, 22)); // Golden.java pins the clock to 10:22 too
    }
    let mut p = 0usize;
    let mut pkt = [0u8; 44];
    let mut px = vec![0u8; 600];
    let mut worst = vec![0i32; fxn];
    let mut first_bad = vec![usize::MAX; fxn];
    let mut over1 = vec![0usize; fxn];
    let mut pkt_bad = 0;
    for f in 0..1500 {
        let s: Vec<i16> = (0..960).map(|i| i16::from_be_bytes([data[p + 2 * i], data[p + 2 * i + 1]])).collect();
        p += 1920;
        an.process(&s, &t, &mut pkt);
        if pkt[..] != data[p..p + 44] {
            // band bytes and flags must match; float fields may differ in the last bit
            if pkt[16..36] != data[p + 16..p + 36] { pkt_bad += 1; }
        }
        p += 44;
        let fr = an.frame();
        for e in 0..fxn {
            fx[e].update(&fr, &t);
            let len = if e < COUNT {
                fx[e].render(e, n, 200.0, &t, &mut px);
                fx[e].apply_drop(&mut px, n);
                n * 3
            } else {
                fx[e].render_matrix(e - COUNT, 114, 11, 200.0, &t, &mut px);
                fx[e].apply_drop(&mut px, 114);
                342
            };
            for i in 0..len {
                let d = (px[i] as i32 - data[p + i] as i32).abs();
                if d > worst[e] { worst[e] = d; }
                if d > 1 { over1[e] += 1; if first_bad[e] == usize::MAX { first_bad[e] = f; } }
            }
            p += len;
        }
    }
    assert_eq!(p, data.len());
    let mut fail = false;
    for e in 0..fxn {
        let name = if e < COUNT { NAMES[e].1.to_string() } else { format!("matrix {}", NAMES[e - COUNT].1) };
        if worst[e] > 1 { fail = true; }
        println!("config {config} {e:2} {name:22} worst {:3}  >1: {:6}  first bad frame {}", worst[e], over1[e],
            if first_bad[e] == usize::MAX { "-".into() } else { first_bad[e].to_string() });
    }
    println!("config {config}: packets with different band bytes: {pkt_bad}");
    assert!(!fail && pkt_bad == 0, "Rust differs from Java");
}

#[test]
fn golden_default() { run(0); }
#[test]
fn golden_custom() { run(1); }

//! Drops, comebacks and the word clock on drops (Rust twins of tools/jvm-tests DropTest, WordsDropTest and
//! ClockTimeOnlyTest): synthetic songs, checked by what the lights do.
use crate::analyzer::AudioAnalyzer;
use crate::effects::*;
use crate::jmath::JRandom;
use crate::tuning::Tuning;
use std::f64::consts::PI;

const SR: u32 = 48000;
const HOP: usize = 960;

fn kick(beat: f64) -> f64 {
    if beat < 0.15 { (-beat * 25.0).exp() * (2.0 * PI * (50.0 + 80.0 * (-beat * 40.0).exp()) * beat).sin() } else { 0.0 }
}

fn sample(v: f64) -> i16 {
    v.clamp(-32768.0, 32767.0) as i16
}

/// 128 BPM track with a build-up and a drop, a breakdown whose bass fades back in slowly, a pause and a new
/// song with full bass at once: exactly one drop, right at the drop; the lights dim in the build-up and flash.
#[test]
fn one_drop_at_the_drop() {
    let t = Tuning::default();
    let mut a = AudioAnalyzer::new(SR);
    let mut fx = DirectEffects::with_random(JRandom::new(1));
    let mut r = JRandom::new(5);
    let mut b = vec![0i16; HOP];
    let mut pk = [0u8; 44];
    let n = 60;
    let mut px = vec![0u8; n * 3];
    let (mut tt, mut prev_n) = (0u64, 0.0);
    let (mut first_drop, mut build_frames) = (-1i64, 0);
    let (mut max_prog, mut build_bri, mut norm_bri, mut drop_bri, mut nb, mut nn) = (0.0f64, 0.0, 0.0, 0.0f64, 0, 0);
    for f in 0..86 * 50i64 {
        for i in 0..HOP {
            let s = tt as f64 / SR as f64;
            tt += 1;
            let (beat, six) = (s % 0.46875, s % 0.1171875);
            let k = kick(beat);
            let bass = 0.35 * (2.0 * PI * [55.0, 55.0, 73.4, 65.4][(s / 2.0) as usize % 4] * s).sin() * (0.6 + 0.4 * (-beat * 6.0).exp());
            let hat = if six < 0.03 { 0.12 * (r.next_double() - 0.5) * (-six * 150.0).exp() } else { 0.0 };
            let pad = 0.05 * ((2.0 * PI * 440.0 * s).sin() + (2.0 * PI * 554.0 * s).sin() + (2.0 * PI * 659.0 * s).sin());
            let noise = r.next_double() - 0.5;
            let hp = noise - prev_n;
            prev_n = noise;
            let v = if s < 16.0 {
                0.7 * (k + bass) + hat + pad
            } else if s < 28.0 {
                let kk = (s - 16.0) / 12.0;
                let div = if kk < 0.5 { 0.46875 } else if kk < 0.8 { 0.234375 } else { 0.1171875 };
                let sn = s % div;
                let snare = if s < 27.5 && sn < 0.06 { (0.1 + 0.25 * kk) * hp * (-sn * 60.0).exp() } else { 0.0 };
                pad * (1.0 - 0.5 * kk) + (0.02 + 0.25 * kk) * hp + snare
            } else if s < 44.0 {
                0.9 * (k + bass) + hat + pad
            } else if s < 56.0 {
                pad + 0.4 * hat
            } else if s < 64.0 {
                let kk = (s - 56.0) / 8.0;
                kk * 0.7 * (k + bass) + hat + pad
            } else if s < 68.0 {
                0.0
            } else {
                0.7 * (k + bass) + hat + pad
            };
            b[i] = sample(v * 32767.0 * 0.6);
        }
        a.process(&b, &t, &mut pk);
        fx.update(&a.frame(), &t);
        fx.render(ENERGY, n, 0.0, &t, &mut px);
        fx.apply_drop(&mut px, n);
        let d = &a.drops;
        if d.count > 0 && first_drop < 0 {
            first_drop = f;
        }
        let bri = px.iter().map(|&v| v as f64).sum::<f64>() / px.len() as f64;
        let s = f as f64 / 50.0;
        if d.state == crate::drops::BUILD {
            build_frames += 1;
            max_prog = max_prog.max(d.progress);
        }
        if s > 25.0 && s < 27.5 {
            build_bri += bri;
            nb += 1;
        }
        if s > 10.0 && s < 15.0 {
            norm_bri += bri;
            nn += 1;
        }
        if first_drop >= 0 && f < first_drop + 3 {
            drop_bri = drop_bri.max(bri);
        }
    }
    let (build_bri, norm_bri) = (build_bri / nb as f64, norm_bri / nn as f64);
    println!("drops {}, first at {:.2} s, build-up {:.1} s, max progress {:.2}, brightness normal {norm_bri:.0} build-up {build_bri:.0} drop {drop_bri:.0}, comebacks {}",
        a.drops.count, first_drop as f64 / 50.0, build_frames as f64 / 50.0, max_prog, a.drops.lifts);
    assert_eq!(a.drops.count, 1);
    assert!((1400..=1408).contains(&first_drop), "drop at frame {first_drop}");
    assert!(build_frames > 200 && max_prog > 0.5);
    assert!(build_bri < norm_bri && drop_bri > 230.0);
    assert!(a.drops.lifts >= 1);
}

/// Three minutes of a steady mix: no drops and no comebacks.
#[test]
fn no_drop_in_a_steady_mix() {
    let t = Tuning::default();
    let mut a = AudioAnalyzer::new(SR);
    let mut r = JRandom::new(5);
    let mut b = vec![0i16; HOP];
    let mut pk = [0u8; 44];
    let mut tt = 0u64;
    for _ in 0..9000 {
        for i in 0..HOP {
            let s = tt as f64 / SR as f64;
            tt += 1;
            let (beat, six) = (s % 0.5, s % 0.125);
            let k = 0.6 * kick(beat);
            let bass = 0.2 * (2.0 * PI * [55.0, 55.0, 73.4, 65.4][(s / 2.0) as usize % 4] * s).sin();
            let chord = (-(s % 1.0) * 3.0).exp() * 0.08 * ((2.0 * PI * 262.0 * s).sin() + (2.0 * PI * 330.0 * s).sin());
            let hat = if six < 0.04 { 0.1 * (r.next_double() - 0.5) * (-six * 80.0).exp() } else { 0.0 };
            let dyn_ = 0.6 + 0.4 * (2.0 * PI * s / 40.0).sin();
            b[i] = sample(dyn_ * (k + bass + chord + hat) * 32767.0 * 0.7);
        }
        a.process(&b, &t, &mut pk);
    }
    println!("steady mix: drops {}, comebacks {}", a.drops.count, a.drops.lifts);
    assert_eq!((a.drops.count, a.drops.lifts), (0, 0));
}

/// A song whose kick and bass stop every 16 s for two bars (comebacks) or less than a bar (fills, not comebacks).
#[test]
fn comebacks_after_breaks_not_fills() {
    let t = Tuning::default();
    let mut a = AudioAnalyzer::new(SR);
    let mut r = JRandom::new(5);
    let mut b = vec![0i16; HOP];
    let mut pk = [0u8; 44];
    let mut tt = 0u64;
    let (mut seen, mut timing) = (0, true);
    let mut at = Vec::new();
    for f in 0..50 * 80 {
        for i in 0..HOP {
            let s = tt as f64 / SR as f64;
            tt += 1;
            let (beat, six, in_bar) = (s % 0.46875, s % 0.1171875, s % 16.0);
            let long_break = ((s / 16.0) as i64) % 2 == 1;
            let brk = s > 10.0 && in_bar >= if long_break { 12.0 } else { 14.5 };
            let bass = 0.35 * (2.0 * PI * 55.0 * s).sin() * (0.6 + 0.4 * (-beat * 6.0).exp());
            let hat = if six < 0.03 { 0.12 * (r.next_double() - 0.5) * (-six * 150.0).exp() } else { 0.0 };
            let pad = 0.05 * ((2.0 * PI * 440.0 * s).sin() + (2.0 * PI * 554.0 * s).sin());
            let v = (if brk { 0.0 } else { 0.7 * (kick(beat) + bass) }) + hat + pad;
            b[i] = sample(v * 32767.0 * 0.6);
        }
        a.process(&b, &t, &mut pk);
        if a.drops.lifts != seen {
            seen = a.drops.lifts;
            let s = f as f64 / 50.0;
            at.push(s);
            timing &= s % 16.0 < 0.3 && ((s / 16.0) as i64) % 2 == 0;
        }
    }
    println!("comebacks at {at:?} s (expected 32, 64), drops {}", a.drops.count);
    assert!(a.drops.lifts == 2 && timing && a.drops.count == 0);
}

/// A steady groove; at frame `drop_at` a comeback is injected into the detector, as if it found one.
fn groove(frames: usize, drop_at: usize, mut each: impl FnMut(usize, &AudioAnalyzer)) {
    let t = Tuning::default();
    let mut a = AudioAnalyzer::new(SR);
    let mut r = JRandom::new(3);
    let mut b = vec![0i16; HOP];
    let mut pk = [0u8; 44];
    let mut tt = 0u64;
    for f in 0..frames {
        for i in 0..HOP {
            let s = tt as f64 / SR as f64;
            tt += 1;
            let (beat, eighth) = (s % 0.5, s % 0.25);
            let k = 0.7 * kick(beat);
            let bass = 0.25 * (2.0 * PI * 55.0 * s).sin() * (0.6 + 0.4 * (-beat * 6.0).exp());
            let hat = if eighth < 0.03 { 0.15 * (r.next_double() - 0.5) * (-eighth * 150.0).exp() } else { 0.0 };
            b[i] = sample((k + bass + hat) * 32767.0 * 0.8);
        }
        a.process(&b, &t, &mut pk);
        if f == drop_at {
            a.drops.lifts += 1;
        }
        each(f, &a);
    }
}

fn lit(px: &[u8], from: usize, to: usize, over: u32) -> usize {
    (from..to).filter(|&p| px[p * 3] as u32 + px[p * 3 + 1] as u32 + px[p * 3 + 2] as u32 > over).count()
}

/// Words on the beat on the 11x10 word clock: on a drop the whole face lights up with the minute dots, then back to the words.
#[test]
fn words_light_the_whole_clock_on_a_drop() {
    const DROP: usize = 250;
    let t = Tuning::default();
    let mut fx = DirectEffects::with_random(JRandom::new(7));
    fx.fixed_time = Some((10, 22));
    let mut px = vec![0u8; 114 * 3];
    let (mut before, mut show, mut dots, mut after, mut nb, mut ns, mut na) = (0.0, 0.0, 0.0, 0.0, 0, 0, 0);
    groove(520, DROP, |f, a| {
        fx.update(&a.frame(), &t);
        fx.render_matrix(WORDS, 114, 11, 0.0, &t, &mut px);
        fx.apply_drop(&mut px, 114);
        let (l, d) = (lit(&px, 0, 110, 90) as f64, lit(&px, 110, 114, 90) as f64);
        if f > 150 && f < DROP {
            before += l;
            nb += 1;
        } else if (DROP..DROP + 100).contains(&f) {
            show += l;
            dots += d;
            ns += 1;
        } else if f > DROP + 240 {
            after += l;
            na += 1;
        }
    });
    let (before, show, dots, after) = (before / nb as f64, show / ns as f64, dots / ns as f64, after / na as f64);
    println!("letters lit: before {before:.1}, drop {show:.1}, minute dots {dots:.1}, after {after:.1}");
    assert!(show > 99.0 && dots > 3.5 && before < 55.0 && after < 55.0);
}

/// "Only the time" on the word clock: only the time letters and its dots light; on a drop, by clock_drop:
/// nothing, the whole clock lit up, or the effect on the whole clock.
#[test]
fn clock_time_only() {
    const DROP: usize = 250;
    let (hh, mm) = (10, 22);
    let (words, want_dots) = italian_time_words(hh, mm);
    let mut mask = [false; 110];
    let face = [[0, 0, 4], [5, 0, 2], [8, 0, 3], [0, 1, 1], [2, 1, 4], [7, 1, 3], [0, 2, 3], [3, 2, 4], [7, 2, 4], [0, 3, 5], [5, 3, 6],
        [0, 4, 6], [6, 4, 5], [0, 5, 7], [8, 5, 3], [0, 6, 6], [7, 6, 4], [0, 7, 1], [2, 7, 2], [5, 7, 6], [0, 8, 5], [5, 8, 6], [0, 9, 5], [6, 9, 5]];
    for wd in words {
        let [x, y, l] = face[wd];
        for k in 0..l {
            mask[y * 11 + x + k] = true;
        }
    }
    let others = mask.iter().filter(|m| !**m).count() as f64;
    for mode in 0..3 {
        for effect in [ENERGY, FIRE, PULSE] {
            let mut t = Tuning::default();
            t.clock_time_only = true;
            t.clock_drop = mode;
            let mut fx = DirectEffects::with_random(JRandom::new(9));
            fx.fixed_time = Some((hh, mm));
            let mut px = vec![0u8; 114 * 3];
            let (mut outside, mut wrong_dots, mut max_before, mut show, mut ns) = (0, 0, 0, 0.0, 0);
            let span = [0, 200, 250][mode as usize];
            groove(520, DROP, |f, a| {
                fx.update(&a.frame(), &t);
                fx.render_matrix(effect, 114, 11, 0.0, &t, &mut px);
                fx.apply_drop(&mut px, 114);
                let lit_all = lit(&px, 0, 110, 30);
                let out = (0..110).filter(|&p| !mask[p] && px[p * 3] as u32 + px[p * 3 + 1] as u32 + px[p * 3 + 2] as u32 > 30).count();
                let dots = lit(&px, 110, 114, 0);
                if !(DROP..DROP + span).contains(&f) {
                    outside += out;
                    if dots as i32 > want_dots {
                        wrong_dots += 1;
                    }
                    if f > 100 {
                        max_before = max_before.max(lit_all);
                    }
                } else if f >= DROP + 30 && f < DROP + 220 {
                    show += out as f64;
                    ns += 1;
                }
            });
            let show = if ns == 0 { 0.0 } else { show / ns as f64 };
            println!("mode {mode} {:10} outside the time {outside}, wrong dots {wrong_dots}, time letters lit {max_before}, others lit in the drop {show:.1}",
                NAMES[effect].1);
            assert!(outside == 0 && wrong_dots == 0 && max_before > 0);
            assert!(mode == 0 || show > if mode == 1 { others * 0.85 } else { 8.0 });
        }
    }
}

// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 LedSync contributors
//! The sync loop: reads the PC's audio, analyses it 50 times a second and sends the effects to every light.
//! Same behaviour and packets as the phone: DNRGB realtime on UDP 21324, WLED Sound Sync on UDP 11988,
//! one colour to Yeelight / Govee / Hue.

use crate::analyzer::{AudioAnalyzer, Frame, PACKET_SIZE};
use crate::audio::{AudioInput, SAMPLE_RATE};
use crate::chain::LightChain;
use crate::drops;
use crate::effects::{DirectEffects, PARTY};
use crate::i18n::t;
use crate::lights::{self, wled, ColorLight};
use crate::prefs;
use crate::tuning::{self, Tuning};
use std::collections::VecDeque;
use std::net::{SocketAddr, ToSocketAddrs, UdpSocket};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::*};
use std::sync::mpsc::{channel, Receiver};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};

pub const SYNC_PORT: u16 = 11988;
pub const REALTIME_PORT: u16 = 21324;
const DNRGB_MAX_LEDS: usize = 489;
const HOP: usize = SAMPLE_RATE as usize / 50; // 20 ms -> 50 packets/s
const COLOR_PIXELS: usize = crate::chain::LAMP_PIXELS;

/// What the window shows about the running sync.
#[derive(Default)]
pub struct Live {
    pub running: AtomicBool,
    pub status: Mutex<String>,
    pub audio_device: Mutex<Option<String>>,
    /// The latest analysed frame, for the window's visualiser and effect previews.
    pub frame: Mutex<Option<Arc<Frame>>>,
    pub frame_no: AtomicU64,
    /// Beats heard so far: the window compares it with the last value it saw, so it never misses one.
    pub peaks: AtomicU64,
    stop: AtomicBool,
    generation: AtomicU64,
    done: Mutex<Option<Receiver<()>>>,
}

pub static LIVE: LazyLock<Live> = LazyLock::new(Live::default);

pub fn running() -> bool {
    LIVE.running.load(SeqCst)
}

pub fn status() -> String {
    LIVE.status.lock().unwrap().clone()
}

fn set_status(s: String) {
    *LIVE.status.lock().unwrap() = s;
}

/// Starts the loop on its own thread. `multicast` = no device: WLED Sound Sync to everyone on 239.0.0.1.
pub fn start(targets: Vec<String>, multicast: bool, demo: bool) {
    if LIVE.running.swap(true, SeqCst) {
        return;
    }
    LIVE.stop.store(false, SeqCst);
    set_status(t("Avvio…", "Starting…").into());
    let run_id = LIVE.generation.fetch_add(1, SeqCst) + 1;
    let (tx, rx) = channel();
    *LIVE.done.lock().unwrap() = Some(rx);
    std::thread::Builder::new()
        .name("ledsync-sync".into())
        .spawn(move || {
            #[cfg(windows)]
            unsafe {
                use windows_sys::Win32::System::Threading::*;
                SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST);
            }
            let result = run_loop(&targets, multicast, demo, run_id);
            
            match result {
                Ok(msg) => set_status(msg),
                Err(e) => {
                    eprintln!("sync error: {e}");
                    set_status(format!("{}{e}", t("Errore: ", "Error: ")));
                }
            }
            *LIVE.frame.lock().unwrap() = None;
            *LIVE.audio_device.lock().unwrap() = None;
            if run_id == LIVE.generation.load(SeqCst) {
                LIVE.running.store(false, SeqCst);
            }

            let _ = tx.send(());
        })
        .ok();
}

/// Stops the loop and waits for it (at most 3 s).
pub fn stop() {
    LIVE.stop.store(true, SeqCst);
    LIVE.running.store(false, SeqCst);
    if let Some(rx) = LIVE.done.lock().unwrap().take() {
        let _ = rx.recv_timeout(Duration::from_secs(3));
    }
}

/// Next effect of the "party" list (tray menu and automatic change).
pub fn next_effect() {
    let e = tuning::edit(|t| {
        let at = PARTY.iter().position(|&e| e == t.direct_effect);
        t.direct_effect = PARTY[at.map(|i| i + 1).unwrap_or(0) % PARTY.len()];
        t.direct_effect
    });
    prefs::put("d_effect", e as i64);
}

fn stopped(run_id: u64) -> bool {
    LIVE.stop.load(SeqCst) || run_id != LIVE.generation.load(SeqCst)
}

/// One WLED (or ESP / ESPHome board): its own LED count, renderer and pixel buffer.
struct Device {
    key: String,
    addr: SocketAddr,
    leds: usize,
    fx: DirectEffects,
    pixels: Vec<u8>,
    is_wled: bool,
    last_sent: Option<Vec<u8>>,
    last_sent_at: Instant,
}

/// A one-colour light: the effect is rendered on a few virtual pixels and averaged.
struct ColorDevice {
    key: String,
    link: Box<dyn ColorLight>,
    fx: DirectEffects,
    pixels: Vec<u8>,
}

enum Item {
    Udp(SocketAddr, Arc<Vec<u8>>),
    /// colour light index, colour or None = off
    Color(usize, Option<[i32; 3]>),
}

fn resolve(host: &str, port: u16) -> Option<SocketAddr> {
    (host, port).to_socket_addrs().ok()?.find(|a| a.is_ipv4())
}

fn run_loop(targets: &[String], multicast: bool, demo: bool, run_id: u64) -> Result<String, String> {
    let tu = tuning::snapshot();
    let mut lamps: Vec<ColorDevice> = Vec::new();
    // LED counts are read in parallel, so a light that is off delays the start by 3 s at most
    let mut pending = Vec::new();
    for key in targets {
        if lights::is_color_key(key) {
            if let Some(link) = lights::for_key(key) {
                lamps.push(ColorDevice { key: key.clone(), link, fx: DirectEffects::default(), pixels: vec![0; COLOR_PIXELS * 3] });
            }
            continue;
        }
        let (k, manual) = (key.clone(), tu.led_count.get(key).copied());
        pending.push((key.clone(), std::thread::spawn(move || {
            let addr = resolve(&k, REALTIME_PORT)?;
            let fetched = wled::led_count(&k); // 0 = no WLED JSON API (word clock, ESPHome)
            let leds = manual.map(|m| m as usize).unwrap_or(if fetched > 0 { fetched as usize } else { 300 }).max(1);
            Some(Device {
                key: k, addr, leds, fx: DirectEffects::default(), pixels: vec![0; leds * 3], is_wled: fetched > 0, last_sent: None,
                last_sent_at: Instant::now(),
            })
        })));
    }
    let mut devices = Vec::new();
    for (key, h) in pending {
        match h.join().ok().flatten() {
            Some(d) => devices.push(d),
            None => set_status(format!("{}{key}", t("Indirizzo non valido: ", "Invalid address: "))),
        }
    }
    let multicast_addr: Option<SocketAddr> = (devices.is_empty() && multicast).then(|| SocketAddr::from(([239, 0, 0, 1], SYNC_PORT)));
    if devices.is_empty() && lamps.is_empty() && multicast_addr.is_none() {
        return Err(t("Nessun dispositivo impostato", "No device set up").into());
    }
    let socket = UdpSocket::bind("0.0.0.0:0").map_err(|e| e.to_string())?;
    let _ = socket.set_multicast_ttl_v4(2);
    for y in lamps.iter_mut() {
        if !tu.disabled.contains(&y.key) {
            y.link.open_async();
        }
    }

    let mut rec = AudioInput::start(tu.mic_mode, demo);
    let mut an = AudioAnalyzer::new(SAMPLE_RATE);
    let mut chain = LightChain::default();
    let mut buf = vec![0i16; HOP];
    let mut packet = [0u8; PACKET_SIZE];
    let mut errors = 0u64;
    let mut last_error: Option<Instant> = None;
    let mut queue: VecDeque<(Instant, Vec<Item>)> = VecDeque::new();
    let mut frame_no: u64 = 0;
    let mut silent_since: Option<Instant> = None;
    let mut next_cycle: Option<Instant> = None;
    let mut cycle_fx = usize::MAX; // effect playing when the timer was last set
    let mut stopped_by_silence = false;

    let result = loop {
        if stopped(run_id) {
            break Ok(());
        }
        frame_no += 1;
        if let Err(e) = rec.read(&mut buf) {
            break Err(e);
        }
        if stopped(run_id) {
            break Ok(());
        }
        *LIVE.audio_device.lock().unwrap() = rec.device();
        let tu = tuning::snapshot();
        an.process(&buf, &tu, &mut packet);
        let frame = Arc::new(an.frame());
        *LIVE.frame.lock().unwrap() = Some(frame.clone());
        LIVE.frame_no.fetch_add(1, SeqCst);
        if frame.peak {
            LIVE.peaks.fetch_add(1, SeqCst);
        }

        // automatic stop after a long silence
        if frame.silent {
            match silent_since {
                None => silent_since = Some(Instant::now()),
                Some(s) if tu.auto_off_min > 0 && s.elapsed() > Duration::from_secs(tu.auto_off_min as u64 * 60) => {
                    stopped_by_silence = true;
                    break Ok(());
                }
                _ => {}
            }
        } else {
            silent_since = None;
        }
        // automatic effect change: when the time is up, wait for a beat so the change lands on the music
        if tu.auto_cycle_sec > 0 && tu.direct_mode {
            let now = Instant::now();
            let period = Duration::from_secs(tu.auto_cycle_sec as u64);
            // an effect picked by hand gets a full turn before the next automatic change
            if tu.direct_effect != cycle_fx {
                cycle_fx = tu.direct_effect;
                next_cycle = Some(now + period);
            }
            let due = *next_cycle.get_or_insert(now + period);
            if now >= due && (frame.peak || now >= due + Duration::from_secs(4)) {
                next_effect();
                cycle_fx = tuning::snapshot().direct_effect;
                next_cycle = Some(now + period);
            }
        } else {
            next_cycle = None;
        }
        let tu = tuning::snapshot();

        let mut items: Vec<Item> = Vec::new();
        let mut active = 0;
        // joined lights: one effect across all of them, as if they were a single long strip
        chain.begin();
        for k in &tu.chain {
            if tu.disabled.contains(k) {
                continue;
            }
            for dv in devices.iter().filter(|d| &d.key == k && (tu.direct_mode || !d.is_wled)) {
                chain.add(k, dv.leds);
            }
            if lamps.iter().any(|y| &y.key == k && y.link.is_open()) {
                chain.add(k, COLOR_PIXELS);
            }
        }
        chain.render(&frame, tu.hue as f64, &tu);
        for dv in devices.iter_mut() {
            if tu.disabled.contains(&dv.key) || (!tu.direct_mode && dv.is_wled) {
                continue; // WLEDs in "WLED effects" mode get the sound sync packet below
            }
            active += 1;
            if !chain.fill(&dv.key, &mut dv.pixels, dv.leds) {
                dv.fx.update(&frame, &tu);
                let effect = tu.effect_for(&dv.key);
                match tu.matrix_width.get(&dv.key) {
                    Some(&w) if w > 0 && (w as usize) <= dv.leds => dv.fx.render_matrix(effect, dv.leds, w as usize, tu.hue as f64, &tu, &mut dv.pixels),
                    _ => dv.fx.render(effect, dv.leds, tu.hue as f64, &tu, &mut dv.pixels),
                }
                dv.fx.apply_drop(&mut dv.pixels, dv.leds);
            }
            finish_frame(&mut dv.pixels, dv.leds, tu.flipped.contains(&dv.key), &dv.key, &tu);
            // skip frames that repeat the last one, but refresh every 500 ms so WLED stays in realtime mode
            let same = dv.last_sent.as_ref() == Some(&dv.pixels);
            if same && dv.last_sent_at.elapsed() < Duration::from_millis(500) {
                continue;
            }
            dv.last_sent = Some(dv.pixels.clone());
            dv.last_sent_at = Instant::now();
            for pk in dnrgb_packets(&dv.pixels, dv.leds) {
                items.push(Item::Udp(dv.addr, Arc::new(pk)));
            }
        }
        if !tu.direct_mode {
            let pk = Arc::new(packet.to_vec());
            for dv in devices.iter().filter(|d| !tu.disabled.contains(&d.key) && d.is_wled) {
                active += 1;
                items.push(Item::Udp(SocketAddr::new(dv.addr.ip(), SYNC_PORT), pk.clone()));
            }
            if let Some(m) = multicast_addr {
                items.push(Item::Udp(m, pk));
                active += 1;
            }
        }
        let mut lamp_note: Option<String> = None;
        for (i, y) in lamps.iter_mut().enumerate() {
            if tu.disabled.contains(&y.key) {
                if y.link.is_open() {
                    items.push(Item::Color(i, None));
                }
                continue;
            }
            if !y.link.is_open() {
                y.link.open_async();
                lamp_note = Some(y.link.error().unwrap_or_else(|| format!("{}{}…", t("Collegamento a ", "Connecting to "), lights::host_of(&y.key))));
                continue;
            }
            if let Some(e) = y.link.error().or_else(|| y.link.note()) {
                lamp_note = Some(e);
            }
            active += 1;
            if !chain.fill(&y.key, &mut y.pixels, COLOR_PIXELS) {
                y.fx.update(&frame, &tu);
                y.fx.render(tu.effect_for(&y.key), COLOR_PIXELS, tu.hue as f64, &tu, &mut y.pixels);
                y.fx.apply_drop(&mut y.pixels, COLOR_PIXELS);
            }
            finish_frame(&mut y.pixels, COLOR_PIXELS, false, &y.key, &tu);
            items.push(Item::Color(i, Some(average_color(&y.pixels, COLOR_PIXELS))));
        }
        if frame_no % 10 == 0 {
            let mut info = if active == 0 {
                t("Tutti i dispositivi sono spenti", "All devices are off").to_string()
            } else {
                format!("{}{active}{}",
                    if tu.direct_mode { t("Effetto attivo su ", "Effect running on ") } else { t("Sound sync verso ", "Sound sync to ") },
                    if active == 1 { t(" dispositivo", " device") } else { t(" dispositivi", " devices") })
            };
            if frame.bpm_confident {
                info += &format!(" · {:.0} BPM", frame.bpm);
            }
            if tu.direct_mode && tu.drop_effects {
                if frame.drop_state == drops::DROP || frame.drop_recent {
                    info += " · DROP!";
                } else if frame.drop_state == drops::BUILD {
                    info += t(" · salita…", " · build-up…");
                }
            }
            if let Some(e) = rec.error() {
                info += &format!("\nAudio: {e}");
            }
            if let Some(n) = &lamp_note {
                info += &format!("\n{n}");
            }
            if last_error.is_none_or(|e| e.elapsed() > Duration::from_secs(3)) {
                set_status(info);
            }
        }
        // optional delay to line up with Bluetooth speakers: hold frames back, send when due
        let now = Instant::now();
        queue.push_back((now, items));
        let delay = Duration::from_millis(tu.delay_ms.max(0) as u64);
        while queue.front().is_some_and(|(at, _)| now.duration_since(*at) >= delay) {
            let (_, due) = queue.pop_front().unwrap();
            for item in due {
                match item {
                    Item::Color(i, c) => {
                        let link = &mut lamps[i].link;
                        match c {
                            None => link.set_off(true),
                            Some(c) => {
                                link.set_off(false);
                                link.show(c[0], c[1], c[2]);
                            }
                        }
                    }
                    Item::Udp(a, pk) => {
                        if let Err(e) = socket.send_to(&pk, a) {
                            errors += 1;
                            if errors % 250 == 1 {
                                set_status(format!("{}{e}", t("Errore di rete: ", "Network error: ")));
                                last_error = Some(Instant::now());
                            }
                        }
                    }
                }
            }
        }
    };
    drop(rec);
    for y in lamps.iter_mut() {
        y.link.dispose();
    }
    result?;
    Ok(if stopped_by_silence {
        format!("{}{}{}", t("Fermato dopo ", "Stopped after "), tu.auto_off_min, t(" minuti di silenzio", " minutes of silence"))
    } else {
        t("Fermato", "Stopped").into()
    })
}

/// Applies the app brightness, the device's own brightness and its direction to a rendered frame.
pub fn finish_frame(px: &mut [u8], leds: usize, flip: bool, key: &str, tu: &Tuning) {
    let own = tu.device_brightness.get(key).map(|&b| b as f64 / 100.0).unwrap_or(1.0);
    let bri = (tu.brightness * own).clamp(0.0, 1.0);
    if bri < 0.999 {
        for v in px[..leds * 3].iter_mut() {
            *v = crate::jmath::round(*v as f64 * bri) as u8;
        }
    }
    if flip {
        let (mut i, mut j) = (0usize, leds.saturating_sub(1));
        while i < j {
            for c in 0..3 {
                px.swap(i * 3 + c, j * 3 + c);
            }
            i += 1;
            j -= 1;
        }
    }
}

/// Average colour of a frame, boosted a little because effects rarely light every pixel.
pub fn average_color(px: &[u8], leds: usize) -> [i32; 3] {
    let mut s = [0u64; 3];
    for i in 0..leds {
        for c in 0..3 {
            s[c] += px[i * 3 + c] as u64;
        }
    }
    s.map(|v| (v as f64 * 1.6 / leds as f64).min(255.0) as i32)
}

/// WLED UDP realtime "DNRGB" (protocol 4): [4, timeout s, start hi, start lo, R,G,B...], 489 LEDs per packet.
pub fn dnrgb_packets(rgb: &[u8], leds: usize) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    let mut start = 0;
    while start < leds {
        let n = DNRGB_MAX_LEDS.min(leds - start);
        let mut p = Vec::with_capacity(4 + n * 3);
        p.extend_from_slice(&[4, 2, (start >> 8) as u8, start as u8]);
        p.extend_from_slice(&rgb[start * 3..(start + n) * 3]);
        out.push(p);
        start += DNRGB_MAX_LEDS;
    }
    out
}

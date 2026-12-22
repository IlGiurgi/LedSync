// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 LedSync contributors
//! The PC's audio as 16-bit mono PCM at 48 kHz: WASAPI loopback of the default output (what the PC is
//! playing), or the default microphone.
//! - Any mix format is accepted: float or integer samples, any channel count, any rate (resampled).
//! - When nothing is playing Windows delivers no loopback packets at all, so silence is generated to keep
//!   the 50 frames per second going.
//! - If the default output changes (headphones, HDMI, Bluetooth) or disappears, capture restarts on the new one.

use std::sync::atomic::{AtomicBool, Ordering::*};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub const SAMPLE_RATE: u32 = 48000;
const OUT_CHUNK: usize = 480; // 10 ms

#[derive(Default)]
pub struct AudioState {
    /// Name of the device being listened to.
    pub device: Mutex<Option<String>>,
    /// Last problem, or None.
    pub error: Mutex<Option<String>>,
}

pub struct AudioInput {
    rx: Receiver<Vec<i16>>,
    pending: Vec<i16>,
    at: usize,
    pub state: Arc<AudioState>,
    stop: Arc<AtomicBool>,
}

/// Collects output samples and hands them over in 10 ms chunks; `false` once LedSync stopped listening.
struct Sink {
    tx: Sender<Vec<i16>>,
    buf: Vec<i16>,
    emitted: u64,
    stop: Arc<AtomicBool>,
}

impl Sink {
    fn put(&mut self, v: f32) -> bool {
        self.buf.push((v.clamp(-1.0, 1.0) * 32767.0) as i16);
        self.buf.len() < OUT_CHUNK || self.flush()
    }

    fn flush(&mut self) -> bool {
        if self.stop.load(Relaxed) {
            return false;
        }
        if self.buf.is_empty() {
            return true;
        }
        self.emitted += self.buf.len() as u64;
        let chunk = std::mem::replace(&mut self.buf, Vec::with_capacity(OUT_CHUNK));
        self.tx.send(chunk).is_ok()
    }

    /// Silence at the real rate since `start`, counted from `start_emitted`.
    fn silence_until(&mut self, start: Instant, start_emitted: u64) -> bool {
        let due = (start.elapsed().as_secs_f64() * SAMPLE_RATE as f64) as u64;
        while self.emitted + self.buf.len() as u64 - start_emitted < due {
            if !self.put(0.0) {
                return false;
            }
        }
        self.flush()
    }
}

impl AudioInput {
    pub fn start(mic: bool, demo: bool) -> AudioInput {
        let (tx, rx) = channel();
        let state = Arc::new(AudioState::default());
        let stop = Arc::new(AtomicBool::new(false));
        let sink = Sink { tx, buf: Vec::with_capacity(OUT_CHUNK), emitted: 0, stop: stop.clone() };
        let st = state.clone();
        std::thread::Builder::new()
            .name("audio".into())
            .spawn(move || {
                if demo {
                    *st.device.lock().unwrap() = Some("demo".into());
                    demo_loop(sink);
                } else {
                    capture_loop(mic, sink, &st);
                }
            })
            .ok();
        AudioInput { rx, pending: Vec::new(), at: 0, state, stop }
    }

    /// Fills `buf` with samples, waiting until they are there. Err when capture ended.
    pub fn read(&mut self, buf: &mut [i16]) -> Result<usize, String> {
        let mut filled = 0;
        while filled < buf.len() {
            if self.at >= self.pending.len() {
                match self.rx.recv_timeout(Duration::from_secs(3)) {
                    Ok(c) => {
                        self.pending = c;
                        self.at = 0;
                    }
                    Err(_) => {
                        return Err(self.state.error.lock().unwrap().clone().unwrap_or_else(|| {
                            crate::i18n::t("La cattura dell'audio si è chiusa", "Audio capture closed").to_string()
                        }))
                    }
                }
            }
            let n = (buf.len() - filled).min(self.pending.len() - self.at);
            buf[filled..filled + n].copy_from_slice(&self.pending[self.at..self.at + n]);
            filled += n;
            self.at += n;
        }
        Ok(filled)
    }

    pub fn device(&self) -> Option<String> {
        self.state.device.lock().unwrap().clone()
    }

    pub fn error(&self) -> Option<String> {
        self.state.error.lock().unwrap().clone()
    }
}

impl Drop for AudioInput {
    fn drop(&mut self) {
        self.stop.store(true, Relaxed);
    }
}

/// Development: a made-up song (kick, bass line, hi-hat, lead) instead of a device, in real time.
fn demo_loop(mut sink: Sink) {
    let start = Instant::now();
    let mut pos: u64 = 0;
    let mut noise = crate::jmath::JRandom::new(7);
    loop {
        let due = start + Duration::from_secs_f64((pos + OUT_CHUNK as u64) as f64 / SAMPLE_RATE as f64);
        if let Some(w) = due.checked_duration_since(Instant::now()) {
            std::thread::sleep(w);
        }
        for i in 0..OUT_CHUNK as u64 {
            let t = (pos + i) as f64 / SAMPLE_RATE as f64;
            let beat = t % 0.5;
            let kick = (2.0 * std::f64::consts::PI * (50.0 + 80.0 * (-beat * 30.0).exp()) * beat).sin() * (-beat * 8.0).exp();
            let bass = 0.3 * (2.0 * std::f64::consts::PI * (55.0 * (1.0 + ((t / 2.0) as i64 % 4) as f64 / 4.0)) * t).sin();
            let hat = if t % 0.25 > 0.125 && t % 0.25 < 0.15 { (noise.next_double() - 0.5) * 0.4 } else { 0.0 };
            let lead = 0.15 * (2.0 * std::f64::consts::PI * 660.0 * (1.0 + ((t * 4.0) as i64 % 3) as f64 / 6.0) * t).sin();
            if !sink.put(((kick * 0.8 + bass + hat + lead) * 12000.0 / 32767.0) as f32) {
                return;
            }
        }
        pos += OUT_CHUNK as u64;
    }
}

#[cfg(not(windows))]
fn capture_loop(_mic: bool, sink: Sink, st: &AudioState) {
    *st.error.lock().unwrap() = Some("audio capture is only available on Windows".into());
    demo_loop(sink);
}

#[cfg(windows)]
fn capture_loop(mic: bool, mut sink: Sink, st: &AudioState) {
    use windows::Win32::Media::Audio::*;
    use windows::Win32::System::Com::*;
    unsafe {
        use windows::Win32::System::Threading::*;
        let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_TIME_CRITICAL);
        let _ = windows::Win32::Media::timeBeginPeriod(1);
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
    let en: IMMDeviceEnumerator = match unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) } {
        Ok(e) => e,
        Err(_) => {
            *st.error.lock().unwrap() = Some("audio system not available".into());
            return;
        }
    };
    while wasapi::capture(&en, mic, &mut sink, st) {}
}

#[cfg(windows)]
mod wasapi {
    use super::{Sink, AudioState, SAMPLE_RATE};
    use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
    use windows::Win32::Media::Audio::*;
    use windows::Win32::Media::KernelStreaming::WAVE_FORMAT_EXTENSIBLE;
    use windows::Win32::Media::Multimedia::WAVE_FORMAT_IEEE_FLOAT;
    use windows::Win32::System::Com::*;
    use std::time::{Duration, Instant};

    struct Resampler {
        pos: f64,
        last: f32,
    }

    impl Resampler {
        /// Linear interpolation to 48 kHz, state kept across packets.
        fn run(&mut self, src: &[f32], rate: u32, sink: &mut Sink) -> bool {
            let step = rate as f64 / SAMPLE_RATE as f64;
            let n = src.len();
            while self.pos < n as f64 {
                let i = self.pos as usize;
                let f = (self.pos - i as f64) as f32;
                let a = if i == 0 { self.last } else { src[i - 1] };
                let b = src[i];
                if !sink.put(a + (b - a) * f) {
                    return false;
                }
                self.pos += step;
            }
            self.pos -= n as f64;
            if n > 0 {
                self.last = src[n - 1];
            }
            true
        }
    }

    fn default_id(en: &IMMDeviceEnumerator, flow: EDataFlow) -> Option<String> {
        unsafe {
            let d = en.GetDefaultAudioEndpoint(flow, eConsole).ok()?;
            let p = d.GetId().ok()?;
            let s = p.to_string().ok();
            CoTaskMemFree(Some(p.0 as *const _));
            s
        }
    }

    fn friendly_name(dev: &IMMDevice) -> Option<String> {
        unsafe {
            let props = dev.OpenPropertyStore(STGM_READ).ok()?;
            let v = props.GetValue(&PKEY_Device_FriendlyName).ok()?;
            let inner = &v.Anonymous.Anonymous;
            if inner.vt.0 != 31 {
                return None; // VT_LPWSTR
            }
            inner.Anonymous.pwszVal.to_string().ok()
        }
    }

    /// One capture session on the current default device. Returns false to quit, true to restart.
    pub fn capture(en: &IMMDeviceEnumerator, mic: bool, sink: &mut Sink, st: &AudioState) -> bool {
        let flow = if mic { eCapture } else { eRender };
        let set_error = |e: &str| *st.error.lock().unwrap() = Some(e.to_string());
        let dev = match unsafe { en.GetDefaultAudioEndpoint(flow, eConsole) } {
            Ok(d) => d,
            Err(_) => {
                set_error(if mic { "no microphone" } else { "no audio output" });
                // still feed silence so the lights stay in sync mode; try again in a moment
                let (t0, e0) = (Instant::now(), sink.emitted + sink.buf.len() as u64);
                for _ in 0..100 {
                    std::thread::sleep(Duration::from_millis(20));
                    if !sink.silence_until(t0, e0) {
                        return false;
                    }
                }
                return true;
            }
        };
        let id = default_id(en, flow);
        if let Some(n) = friendly_name(&dev) {
            *st.device.lock().unwrap() = Some(n);
            *st.error.lock().unwrap() = None;
        }
        let client: IAudioClient = match unsafe { dev.Activate(CLSCTX_ALL, None) } {
            Ok(c) => c,
            Err(e) => {
                set_error(&format!("capture failed 0x{:08x}", e.code().0));
                std::thread::sleep(Duration::from_secs(1));
                return true;
            }
        };
        let wf_ptr = match unsafe { client.GetMixFormat() } {
            Ok(p) => p,
            Err(e) => {
                set_error(&format!("capture failed 0x{:08x}", e.code().0));
                std::thread::sleep(Duration::from_secs(1));
                return true;
            }
        };
        let keep = run(&client, wf_ptr, mic, sink, en, flow, id.as_deref(), &set_error);
        unsafe {
            let _ = client.Stop();
            CoTaskMemFree(Some(wf_ptr as *const _));
        }
        keep
    }

    #[allow(clippy::too_many_arguments)]
    fn run(client: &IAudioClient, wf_ptr: *mut WAVEFORMATEX, mic: bool, sink: &mut Sink, en: &IMMDeviceEnumerator, flow: EDataFlow,
        id: Option<&str>, set_error: &dyn Fn(&str)) -> bool {
        let wf = unsafe { std::ptr::read_unaligned(wf_ptr) };
        let flags = if mic { 0 } else { AUDCLNT_STREAMFLAGS_LOOPBACK };
        let cap: IAudioCaptureClient = match unsafe {
            client.Initialize(AUDCLNT_SHAREMODE_SHARED, flags, 2_000_000, 0, wf_ptr, None).and_then(|_| client.GetService()).and_then(|c| {
                client.Start()?;
                Ok(c)
            })
        } {
            Ok(c) => c,
            Err(e) => {
                set_error(&format!("capture failed 0x{:08x}", e.code().0));
                std::thread::sleep(Duration::from_secs(1));
                return true;
            }
        };
        let tag = wf.wFormatTag as u32;
        let is_float = tag == WAVE_FORMAT_IEEE_FLOAT
            || (tag == WAVE_FORMAT_EXTENSIBLE && {
                // the subtype GUID carries the format tag in Data1 (KSDATAFORMAT_SUBTYPE_IEEE_FLOAT = 3)
                let ext = unsafe { std::ptr::read_unaligned(wf_ptr as *const WAVEFORMATEXTENSIBLE) };
                let sub = ext.SubFormat;
                sub.data1 == WAVE_FORMAT_IEEE_FLOAT
            });
        let (ch, bits, block, rate) = (wf.nChannels as usize, wf.wBitsPerSample, wf.nBlockAlign as usize, wf.nSamplesPerSec);
        let mut tmp = vec![0f32; rate as usize];
        let mut rs = Resampler { pos: 0.0, last: 0.0 };
        let t0 = Instant::now();
        let start_emitted = sink.emitted + sink.buf.len() as u64;
        let mut last_packet = t0;
        let mut last_check = t0;
        loop {
            std::thread::sleep(Duration::from_millis(5));
            let mut packet = match unsafe { cap.GetNextPacketSize() } {
                Ok(p) => p,
                Err(_) => return true, // device invalidated: restart on the new default
            };
            while packet > 0 {
                let mut data: *mut u8 = std::ptr::null_mut();
                let mut frames = 0u32;
                let mut fl = 0u32;
                if unsafe { cap.GetBuffer(&mut data, &mut frames, &mut fl, None, None) }.is_err() {
                    return true;
                }
                let n = (frames as usize).min(rate as usize);
                let silent = fl & (AUDCLNT_BUFFERFLAGS_SILENT.0 as u32) != 0;
                for i in 0..n {
                    tmp[i] = if silent || data.is_null() { 0.0 } else { mono(unsafe { data.add(i * block) }, ch, bits, is_float) };
                }
                let _ = unsafe { cap.ReleaseBuffer(frames) };
                if !rs.run(&tmp[..n], rate, sink) {
                    return false;
                }
                last_packet = Instant::now();
                packet = match unsafe { cap.GetNextPacketSize() } {
                    Ok(p) => p,
                    Err(_) => return true,
                };
            }
            // nothing playing: Windows sends nothing, so make the silence ourselves at the real rate
            if !mic && last_packet.elapsed() > Duration::from_millis(40) {
                if !sink.silence_until(t0, start_emitted) {
                    return false;
                }
            }
            if !sink.flush() {
                return false;
            }
            // every 2 s: has the user picked another default device?
            if last_check.elapsed() > Duration::from_secs(2) {
                last_check = Instant::now();
                if let Some(id) = id {
                    if default_id(en, flow).is_some_and(|now| now != id) {
                        return true;
                    }
                }
            }
        }
    }

    /// Mixes one frame of any format down to a mono float.
    fn mono(p: *const u8, ch: usize, bits: u16, is_float: bool) -> f32 {
        let mut sum = 0f32;
        unsafe {
            for c in 0..ch {
                sum += match (is_float, bits) {
                    (true, 32) => std::ptr::read_unaligned((p as *const f32).add(c)),
                    (true, 64) => std::ptr::read_unaligned((p as *const f64).add(c)) as f32,
                    (_, 16) => std::ptr::read_unaligned((p as *const i16).add(c)) as f32 / 32768.0,
                    (_, 24) => {
                        let s = p.add(c * 3);
                        let v = ((*s as u32) << 8 | (*s.add(1) as u32) << 16 | (*s.add(2) as u32) << 24) as i32;
                        v as f32 / 2147483648.0
                    }
                    (_, 32) => std::ptr::read_unaligned((p as *const i32).add(c)) as f32 / 2147483648.0,
                    (_, 8) => (*p.add(c) as f32 - 128.0) / 128.0,
                    _ => 0.0,
                };
            }
        }
        sum / ch.max(1) as f32
    }
}

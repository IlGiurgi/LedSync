// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 LedSync contributors
//! Yeelight LAN control (needs "LAN Control" switched on in the Yeelight app).
//! Normal commands are limited to about one per second, so this first tries Yeelight's "music mode":
//! the light connects back to a TCP server on the PC and then accepts commands without limit.
//! If music mode does not work it falls back to normal mode (about one change per second).
//! Opening happens on its own thread and is retried every 10 s, so the audio never waits for the light.

use super::{now_ms, split_colour, ColorLight};
use crate::i18n::t;
use std::io::{BufRead, BufReader, ErrorKind, Read, Write};
use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU32, AtomicU8, Ordering::*};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub const PORT: u16 = 55443;
const CLOSED: u8 = 0;
const MUSIC: u8 = 1;
const BASIC: u8 = 2;

struct Conn {
    control: TcpStream,
    music: Option<TcpStream>,
}

struct Shared {
    ip: String,
    mode: AtomicU8,
    connecting: AtomicBool,
    disposed: AtomicBool,
    fresh: AtomicBool,
    busy_since: AtomicI64,
    cmd_id: AtomicU32,
    error: Mutex<Option<String>>,
    conn: Mutex<Option<Conn>>,
}

impl Shared {
    fn command(&self, method: &str, params: &str) -> String {
        format!("{{\"id\":{},\"method\":\"{method}\",\"params\":[{params}]}}\r\n", self.cmd_id.fetch_add(1, Relaxed))
    }

    fn set_error(&self, e: Option<String>) {
        *self.error.lock().unwrap() = e;
    }

    fn close(&self) {
        self.mode.store(CLOSED, SeqCst);
        if let Some(mut c) = self.conn.lock().unwrap().take() {
            if c.music.is_some() {
                let _ = c.control.write_all(self.command("set_music", "0").as_bytes());
            }
            if let Some(m) = &c.music {
                let _ = m.shutdown(Shutdown::Both);
            }
            let _ = c.control.shutdown(Shutdown::Both);
        }
    }

    /// The stream commands go to: the music connection, or the control one in normal mode.
    fn out(&self) -> Option<TcpStream> {
        let c = self.conn.lock().unwrap();
        let c = c.as_ref()?;
        c.music.as_ref().unwrap_or(&c.control).try_clone().ok()
    }

    /// Connects (blocking, up to ~7 s), turns the light on and picks music mode or the slower normal mode.
    fn open(&self) -> bool {
        self.close();
        match self.try_open() {
            Ok((conn, mode)) => {
                *self.conn.lock().unwrap() = Some(conn);
                self.mode.store(mode, SeqCst);
                self.fresh.store(true, SeqCst);
                self.set_error(None);
                true
            }
            Err(e) => {
                self.set_error(Some(format!("Yeelight {}: {e}", self.ip)));
                self.close();
                false
            }
        }
    }

    fn try_open(&self) -> Result<(Conn, u8), String> {
        let addr: SocketAddr = format!("{}:{PORT}", self.ip).parse().map_err(|_| t("indirizzo non valido", "invalid address").to_string())?;
        let mut control = TcpStream::connect_timeout(&addr, Duration::from_secs(3)).map_err(|e| explain(&e))?;
        control.write_all(self.command("set_power", "\"on\",\"smooth\",300").as_bytes()).map_err(|e| explain(&e))?;
        let pc_ip = control.local_addr().map_err(|e| e.to_string())?.ip();
        let server = TcpListener::bind((pc_ip, 0)).map_err(|e| e.to_string())?;
        let port = server.local_addr().map_err(|e| e.to_string())?.port();
        control.write_all(self.command("set_music", &format!("1,\"{pc_ip}\",{port}")).as_bytes()).map_err(|e| explain(&e))?;
        let _ = control.flush();
        // wait up to 4 s for the light to call back
        server.set_nonblocking(true).map_err(|e| e.to_string())?;
        let until = Instant::now() + Duration::from_secs(4);
        while Instant::now() < until {
            match server.accept() {
                Ok((music, _)) => {
                    let _ = music.set_nonblocking(false);
                    let _ = music.set_nodelay(true);
                    let _ = music.set_write_timeout(Some(Duration::from_secs(5)));
                    return Ok((Conn { control, music: Some(music) }, MUSIC));
                }
                Err(e) if e.kind() == ErrorKind::WouldBlock => std::thread::sleep(Duration::from_millis(50)),
                Err(e) => return Err(e.to_string()),
            }
        }
        // the light did not call back (some models, or the firewall blocks incoming connections):
        // normal mode; the light answers every command here, so read the answers so they never pile up
        if let Ok(mut r) = control.try_clone() {
            std::thread::spawn(move || {
                let mut b = [0u8; 512];
                while matches!(r.read(&mut b), Ok(n) if n > 0) {}
            });
        }
        let _ = control.set_write_timeout(Some(Duration::from_secs(5)));
        Ok((Conn { control, music: None }, BASIC))
    }
}

pub struct Yeelight {
    sh: Arc<Shared>,
    writer: Sender<(TcpStream, Vec<u8>)>,
    last_try: i64,
    last_send: i64,
    last_rgb: i32,
    last_bright: i32,
    off: bool,
}

fn explain(e: &std::io::Error) -> String {
    match e.kind() {
        ErrorKind::ConnectionRefused => t("connessione rifiutata: attiva \"Controllo LAN\" nell'app Yeelight",
            "connection refused: switch on \"LAN Control\" in the Yeelight app").into(),
        ErrorKind::TimedOut | ErrorKind::WouldBlock => t("non raggiungibile (spenta dalla corrente o IP cambiato?)",
            "not reachable (powered off or new IP?)").into(),
        _ => e.to_string(),
    }
}

impl Yeelight {
    pub fn new(ip: &str) -> Self {
        let sh = Arc::new(Shared {
            ip: ip.into(), mode: AtomicU8::new(CLOSED), connecting: AtomicBool::new(false), disposed: AtomicBool::new(false),
            fresh: AtomicBool::new(false), busy_since: AtomicI64::new(0), cmd_id: AtomicU32::new(1), error: Mutex::new(None),
            conn: Mutex::new(None),
        });
        // writes happen on their own thread: if the Wi-Fi drops, a TCP write can block and must never stall the audio
        let (tx, rx) = channel::<(TcpStream, Vec<u8>)>();
        let w = sh.clone();
        std::thread::Builder::new()
            .name("yeelight-write".into())
            .spawn(move || {
                for (mut s, data) in rx {
                    if s.write_all(&data).and_then(|_| s.flush()).is_err() {
                        w.set_error(Some(format!("Yeelight {}{}", w.ip, t(": collegamento perso, riprovo", ": connection lost, retrying"))));
                        w.close();
                    }
                    w.busy_since.store(0, SeqCst);
                }
            })
            .ok();
        Yeelight { sh, writer: tx, last_try: i64::MIN / 2, last_send: 0, last_rgb: -1, last_bright: -1, off: false }
    }

    fn mode(&self) -> u8 {
        self.sh.mode.load(SeqCst)
    }

    fn take_fresh(&mut self) {
        if self.sh.fresh.swap(false, SeqCst) {
            self.last_rgb = -1;
            self.last_bright = -1;
            self.off = false;
        }
    }

    /// While a write is pending new commands are dropped; after 3 s the link is reset.
    fn send(&mut self, text: &str) -> bool {
        let Some(out) = self.sh.out() else { return false };
        let now = now_ms();
        let busy = self.sh.busy_since.load(SeqCst);
        if busy != 0 {
            if now - busy > 3000 {
                self.sh.set_error(Some(format!("Yeelight {}{}", self.sh.ip, t(": non risponde, riprovo", ": not responding, retrying"))));
                self.sh.close();
            }
            return false;
        }
        self.sh.busy_since.store(now, SeqCst);
        if self.writer.send((out, text.as_bytes().to_vec())).is_err() {
            self.sh.busy_since.store(0, SeqCst);
            return false;
        }
        true
    }
}

impl ColorLight for Yeelight {
    fn open_async(&mut self) {
        let now = now_ms();
        let sh = &self.sh;
        if sh.disposed.load(SeqCst) || sh.mode.load(SeqCst) != CLOSED || sh.connecting.load(SeqCst) || now - self.last_try < 10_000 {
            return;
        }
        self.last_try = now;
        sh.connecting.store(true, SeqCst);
        let sh = sh.clone();
        std::thread::spawn(move || {
            sh.open();
            if sh.disposed.load(SeqCst) {
                sh.close();
            }
            sh.connecting.store(false, SeqCst);
        });
    }

    fn is_open(&self) -> bool {
        self.mode() != CLOSED && self.sh.conn.lock().unwrap().is_some()
    }

    fn dispose(&mut self) {
        self.sh.disposed.store(true, SeqCst);
        self.sh.close();
    }

    fn error(&self) -> Option<String> {
        self.sh.error.lock().unwrap().clone()
    }

    fn note(&self) -> Option<String> {
        (self.mode() == BASIC).then(|| {
            t("Yeelight in modalità lenta (la modalità musica non risponde)", "Yeelight in slow mode (music mode does not respond)").to_string()
        })
    }

    fn show(&mut self, r: i32, g: i32, b: i32) {
        if !self.is_open() {
            self.open_async();
            return;
        }
        self.take_fresh();
        let now = now_ms();
        let (bright, rgb) = split_colour(r, g, b, 100.0);
        let rgb = match rgb {
            Some(0) => 0xFFFFFF,
            Some(c) => c,
            None => if self.last_rgb > 0 { self.last_rgb } else { 0xFFFFFF },
        };
        let mut color_changed = rgb != self.last_rgb;
        let mut bright_changed = (bright - self.last_bright).abs() >= 2;
        let mut cmd = String::new();
        let music = self.mode() == MUSIC;
        if music {
            // music mode: no limit, but keep it to ~16 per second so the light can keep up
            if now - self.last_send < 60 || (!color_changed && !bright_changed && now - self.last_send < 1000) {
                return;
            }
            if color_changed {
                cmd += &self.sh.command("set_rgb", &format!("{rgb},\"sudden\",0"));
            }
            if bright_changed || !color_changed {
                cmd += &self.sh.command("set_bright", &format!("{bright},\"sudden\",0"));
            }
        } else {
            // normal mode: the light accepts ~1 command per second, so send one smooth change at a time
            if now - self.last_send < 1100 {
                return;
            }
            if bright_changed && (!color_changed || (bright - self.last_bright).abs() > 25) {
                cmd += &self.sh.command("set_bright", &format!("{bright},\"smooth\",500"));
                color_changed = false;
            } else if color_changed {
                cmd += &self.sh.command("set_rgb", &format!("{rgb},\"smooth\",500"));
                bright_changed = false;
            } else {
                return;
            }
        }
        if self.send(&cmd) {
            self.last_send = now;
            if color_changed {
                self.last_rgb = rgb;
            }
            if bright_changed || music {
                self.last_bright = bright;
            }
        }
    }

    fn set_off(&mut self, want_off: bool) {
        if !self.is_open() {
            if !want_off {
                self.open_async();
            }
            return;
        }
        self.take_fresh();
        if want_off == self.off {
            return;
        }
        let c = self.sh.command("set_power", if want_off { "\"off\",\"smooth\",300" } else { "\"on\",\"smooth\",300" });
        if self.send(&c) {
            self.off = want_off;
            self.last_rgb = -1;
            self.last_send = now_ms();
        }
    }
}

impl Drop for Yeelight {
    fn drop(&mut self) {
        self.dispose();
    }
}

/// One-shot power command over a fresh connection.
pub fn power(ip: &str, on: bool) {
    let Ok(addr) = format!("{ip}:{PORT}").parse::<SocketAddr>() else { return };
    if let Ok(mut s) = TcpStream::connect_timeout(&addr, Duration::from_secs(3)) {
        let p = if on { "\"on\",\"smooth\",300" } else { "\"off\",\"smooth\",300" };
        let _ = s.write_all(format!("{{\"id\":1,\"method\":\"set_power\",\"params\":[{p}]}}\r\n").as_bytes());
        let _ = s.flush();
    }
}

/// Step-by-step check used by the "Test light" item: connection, a red/green flash, then music mode.
pub fn test(ip: &str) -> String {
    let mut rep = String::new();
    let tmp = Yeelight::new(ip);
    let cmd = |m: &str, p: &str| tmp.sh.command(m, p);
    let res = (|| -> Result<(), std::io::Error> {
        let addr: SocketAddr = format!("{ip}:{PORT}").parse().map_err(|_| std::io::Error::new(ErrorKind::InvalidInput, "invalid address"))?;
        let mut s = TcpStream::connect_timeout(&addr, Duration::from_secs(3))?;
        s.set_read_timeout(Some(Duration::from_secs(2)))?;
        rep += t("✓ Collegata (Controllo LAN attivo)\n", "✓ Connected (LAN Control is on)\n");
        let mut input = BufReader::new(s.try_clone()?);
        s.write_all(cmd("get_prop", "\"power\",\"bright\",\"rgb\",\"color_mode\"").as_bytes())?;
        match read_result(&mut input) {
            Some(p) => rep += &format!("{}{p}\n", t("✓ Risponde: ", "✓ Answers: ")),
            None => rep += t("✗ Non risponde ai comandi\n", "✗ Does not answer commands\n"),
        }
        s.write_all(cmd("set_power", "\"on\",\"sudden\",0").as_bytes())?;
        s.write_all(cmd("set_rgb", "16711680,\"sudden\",0").as_bytes())?;
        read_result(&mut input);
        let rgb_reply = read_result(&mut input);
        if rgb_reply.as_deref().is_some_and(|r| r.contains("ok")) {
            rep += t("✓ Colore rosso accettato\n", "✓ Red colour accepted\n");
        } else {
            rep += &format!("{}{}\n", t("✗ Colore rifiutato: ", "✗ Colour refused: "), rgb_reply.unwrap_or_else(|| "null".into()));
        }
        std::thread::sleep(Duration::from_millis(1200));
        s.write_all(cmd("set_rgb", "65280,\"smooth\",300").as_bytes())?;
        read_result(&mut input);
        Ok(())
    })();
    if let Err(e) = res {
        rep += &format!("✗ {}", explain(&e));
        return rep.trim().to_string();
    }
    let mut link = Yeelight::new(ip);
    if link.sh.open() {
        if link.mode() == MUSIC {
            rep += t("✓ Modalità musica attiva (veloce)\n", "✓ Music mode on (fast)\n");
            for i in 0..6 {
                link.last_send = 0;
                link.show(if i % 2 == 0 { 0 } else { 255 }, 0, if i % 2 == 0 { 255 } else { 0 });
                std::thread::sleep(Duration::from_millis(250));
            }
        } else {
            rep += t("! Modalità musica non disponibile: userò quella lenta (~1 cambio al secondo)\n",
                "! Music mode not available: using slow mode (~1 change per second)\n");
        }
        link.sh.close();
    } else {
        rep += &format!("✗ {}\n", link.error().unwrap_or_default());
    }
    rep.trim().to_string()
}

fn read_result(input: &mut impl BufRead) -> Option<String> {
    for _ in 0..5 {
        let mut line = String::new();
        if input.read_line(&mut line).ok()? == 0 {
            return None;
        }
        if line.contains("\"result\"") || line.contains("\"error\"") {
            return Some(match line.find("\"result\"") {
                Some(a) => line[a + 9..].replace('}', "").trim().to_string(),
                None => line.trim().to_string(),
            });
        }
    }
    None
}

/// "Location" and other headers of an SSDP answer.
pub fn header<'a>(reply: &'a str, name: &str) -> Option<&'a str> {
    reply.split("\r\n").find_map(|l| {
        let (k, v) = l.split_once(':')?;
        k.trim().eq_ignore_ascii_case(name).then(|| v.trim())
    })
}

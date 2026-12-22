// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 LedSync contributors
//! Govee "LAN API": JSON over UDP. Needs "LAN Control" switched on for the light in the Govee Home app.
//! Discovery: multicast scan to 239.255.255.250:4001, answers on port 4002. Commands go to port 4003.

use super::{now_ms, split_colour, ColorLight};
use std::net::{SocketAddr, UdpSocket};

pub const SCAN_PORT: u16 = 4001;
pub const REPLY_PORT: u16 = 4002;
pub const CMD_PORT: u16 = 4003;

pub struct Govee {
    ip: String,
    socket: Option<(UdpSocket, SocketAddr)>,
    error: Option<String>,
    last_send: i64,
    last_bri_send: i64,
    last_rgb: i32,
    last_bright: i32,
    off: bool,
    disposed: bool,
}

impl Govee {
    pub fn new(ip: &str) -> Self {
        Govee { ip: ip.into(), socket: None, error: None, last_send: 0, last_bri_send: 0, last_rgb: -1, last_bright: -1, off: false, disposed: false }
    }

    fn send(&self, json: &str) -> std::io::Result<()> {
        if let Some((s, a)) = &self.socket {
            s.send_to(json.as_bytes(), a)?;
        }
        Ok(())
    }
}

impl ColorLight for Govee {
    fn open_async(&mut self) {
        if self.socket.is_some() || self.disposed {
            return;
        }
        let r = (|| -> Result<(UdpSocket, SocketAddr), String> {
            let a: SocketAddr = format!("{}:{CMD_PORT}", self.ip).parse().map_err(|_| "invalid address".to_string())?;
            let s = UdpSocket::bind("0.0.0.0:0").map_err(|e| e.to_string())?;
            Ok((s, a))
        })();
        match r {
            Ok(s) => {
                self.socket = Some(s);
                let _ = self.send(r#"{"msg":{"cmd":"turn","data":{"value":1}}}"#);
                self.error = None;
            }
            Err(e) => self.error = Some(format!("Govee {}: {e}", self.ip)),
        }
    }

    fn is_open(&self) -> bool {
        self.socket.is_some()
    }

    fn show(&mut self, r: i32, g: i32, b: i32) {
        if self.socket.is_none() {
            self.open_async();
            return;
        }
        let now = now_ms();
        if now - self.last_send < 50 {
            return;
        }
        let (bright, rgb) = split_colour(r, g, b, 100.0);
        let rgb = rgb.unwrap_or(if self.last_rgb > 0 { self.last_rgb } else { 0xFFFFFF });
        let color_changed = rgb != self.last_rgb;
        let bright_changed = (bright - self.last_bright).abs() >= 3;
        if !color_changed && !bright_changed && now - self.last_send < 1000 {
            return;
        }
        let mut res = Ok(());
        if color_changed || !bright_changed {
            res = self.send(&format!(
                r#"{{"msg":{{"cmd":"colorwc","data":{{"color":{{"r":{},"g":{},"b":{}}},"colorTemInKelvin":0}}}}}}"#,
                rgb >> 16 & 255, rgb >> 8 & 255, rgb & 255
            ));
            self.last_rgb = rgb;
        }
        if res.is_ok() && bright_changed && now - self.last_bri_send >= 50 {
            res = self.send(&format!(r#"{{"msg":{{"cmd":"brightness","data":{{"value":{bright}}}}}}}"#));
            self.last_bright = bright;
            self.last_bri_send = now;
        }
        match res {
            Ok(()) => self.last_send = now,
            Err(e) => self.error = Some(format!("Govee {}: {e}", self.ip)),
        }
    }

    fn set_off(&mut self, want_off: bool) {
        if self.socket.is_none() {
            if !want_off {
                self.open_async();
            }
            return;
        }
        if want_off == self.off {
            return;
        }
        if self.send(&format!(r#"{{"msg":{{"cmd":"turn","data":{{"value":{}}}}}}}"#, if want_off { 0 } else { 1 })).is_ok() {
            self.off = want_off;
            self.last_rgb = -1;
        }
    }

    fn error(&self) -> Option<String> {
        self.error.clone()
    }

    fn dispose(&mut self) {
        self.disposed = true;
        self.socket = None;
    }
}

pub fn power(ip: &str, on: bool) {
    if let Ok(s) = UdpSocket::bind("0.0.0.0:0") {
        let _ = s.send_to(format!(r#"{{"msg":{{"cmd":"turn","data":{{"value":{}}}}}}}"#, on as i32).as_bytes(), (ip, CMD_PORT));
    }
}

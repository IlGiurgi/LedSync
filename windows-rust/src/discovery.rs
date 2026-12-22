// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 LedSync contributors
//! Finds lights on the home network: WLED, ESP boards and Hue bridges by asking every address of the local
//! network (works on any router), plus mDNS (WLED, Hue, ESPHome), Yeelight SSDP and the Govee scan, each
//! sent on every real network of the PC. Results arrive as they are found: key ("ip" WLED/ESP,
//! "hb:ip" Hue bridge, "y:ip", "g:ip"), a name and the kind.

use crate::http;
use crate::lights::{govee, wled, yeelight};
use crate::netif;
use serde_json::Value;
use socket2::{Domain, Protocol, Socket, Type};
use std::collections::HashSet;
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4, TcpStream, UdpSocket};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub type Found = Arc<dyn Fn(String, String, &'static str) + Send + Sync>;

/// Runs the whole search on background threads; `done` is called at the end.
pub fn run(found_cb: impl Fn(String, String, &'static str) + Send + Sync + 'static, done: impl FnOnce() + Send + 'static) {
    let t0 = Instant::now();
    let seen = Mutex::new(HashSet::new());
    // the first answer has the best name (mDNS / SSDP before the address scan); every result is logged
    let found: Found = Arc::new(move |k: String, n: String, kind: &'static str| {
        if !seen.lock().unwrap().insert(k.clone()) {
            return;
        }
        eprintln!("search: found {k} ({n}, {kind}) after {} ms", t0.elapsed().as_millis());
        found_cb(k, n, kind);
    });
    std::thread::spawn(move || {
        let hosts = netif::local_hosts();
        eprintln!("search: probing {} addresses on {:?}", hosts.len(), netif::networks());
        let mut jobs = Vec::new();
        for f in [yeelight_ssdp as fn(&Found), govee_scan, mdns] {
            let fc = found.clone();
            jobs.push(std::thread::spawn(move || f(&fc)));
        }
        let queue = Arc::new(Mutex::new(hosts));
        for _ in 0..96 {
            let (q, fc) = (queue.clone(), found.clone());
            jobs.push(std::thread::spawn(move || {
                loop {
                    let Some(h) = q.lock().unwrap().pop() else { break };
                    probe(h, &fc);
                }
            }));
        }
        for j in jobs {
            let _ = j.join();
        }
        eprintln!("search: done after {} ms", t0.elapsed().as_millis());
        done();
    });
}

fn open(host: Ipv4Addr, port: u16) -> bool {
    TcpStream::connect_timeout(&SocketAddr::from((host, port)), Duration::from_millis(600)).is_ok()
}

fn probe(host: Ipv4Addr, found: &Found) {
    let h = host.to_string();
    // Yeelight with "LAN Control" on listens on TCP 55443: found even when its multicast answer gets lost
    if open(host, yeelight::PORT) {
        found(format!("y:{h}"), "Yeelight".into(), "yeelight");
    }
    // ESPHome's native API: its "wled" light effect then takes the same realtime packets as WLED
    if open(host, 6053) {
        found(h.clone(), "ESPHome".into(), "esphome");
    }
    if !open(host, 80) {
        return;
    }
    if let Some(info) = wled::info(&h, 1500) {
        found(h.clone(), info["name"].as_str().unwrap_or("WLED").to_string(), "wled");
        return;
    }
    // ESP boards with their own firmware (e.g. a word clock fed by LedSync) answer like the Arduino web server
    if let Ok(body) = http::get_any_status(&format!("http://{h}/json/info"), 1500) {
        if body.starts_with("Requested a non-existing page") {
            found(h, "ESP".into(), "esp");
            return;
        }
    }
    if let Ok(cfg) = http::get(&format!("http://{h}/api/config"), 1500) {
        if let Ok(v) = serde_json::from_str::<Value>(&cfg) {
            if v.get("bridgeid").is_some() {
                found(format!("hb:{h}"), v["name"].as_str().unwrap_or("Philips Hue").to_string(), "hue");
            }
        }
    }
}

/// UDP sockets bound to each of the PC's real network addresses, with multicast sent out of that network.
fn sockets_per_network(ttl: u32) -> Vec<UdpSocket> {
    let mut out = Vec::new();
    for n in netif::networks() {
        let s = (|| -> std::io::Result<UdpSocket> {
            let s = Socket::new(Domain::IPV4, Type::DGRAM, Some(Protocol::UDP))?;
            s.bind(&SocketAddr::from((n.ip, 0)).into())?;
            s.set_multicast_if_v4(&n.ip)?;
            s.set_multicast_ttl_v4(ttl)?;
            s.set_read_timeout(Some(Duration::from_millis(200)))?;
            Ok(s.into())
        })();
        if let Ok(s) = s {
            out.push(s);
        }
    }
    out
}

/// Sends `msg` three times on every network and hands each answer to `answer`, for 4 s.
fn multicast_search(group: SocketAddrV4, msg: &[u8], ttl: u32, mut answer: impl FnMut(&[u8], SocketAddr)) {
    let socks = sockets_per_network(ttl);
    let end = Instant::now() + Duration::from_secs(4);
    let mut round = 0;
    let mut buf = vec![0u8; 9000];
    while Instant::now() < end && !socks.is_empty() {
        if round < 3 {
            for s in &socks {
                let _ = s.send_to(msg, group);
            }
        }
        round += 1;
        for s in &socks {
            if let Ok((n, from)) = s.recv_from(&mut buf) {
                answer(&buf[..n], from);
            }
        }
    }
}

/// Yeelight SSDP (239.255.255.250:1982), answered to the asking socket.
fn yeelight_ssdp(found: &Found) {
    let msg = b"M-SEARCH * HTTP/1.1\r\nHOST: 239.255.255.250:1982\r\nMAN: \"ssdp:discover\"\r\nST: wifi_bulb\r\n";
    multicast_search(SocketAddrV4::new(Ipv4Addr::new(239, 255, 255, 250), 1982), msg, 4, |data, _| {
        let reply = String::from_utf8_lossy(data);
        let Some(loc) = yeelight::header(&reply, "Location") else { return };
        let Some(rest) = loc.strip_prefix("yeelight://") else { return };
        let host = rest.split(':').next().unwrap_or("").to_string();
        let name = match yeelight::header(&reply, "name") {
            Some(n) if !n.is_empty() => n.to_string(),
            _ => format!("Yeelight {}", yeelight::header(&reply, "model").unwrap_or("")),
        };
        found(format!("y:{host}"), name, "yeelight");
    });
}

/// Govee LAN API: "scan" to 239.255.255.250:4001 on every network, answers arrive on port 4002.
fn govee_scan(found: &Found) {
    let inbox = (|| -> std::io::Result<UdpSocket> {
        let s = Socket::new(Domain::IPV4, Type::DGRAM, Some(Protocol::UDP))?;
        s.set_reuse_address(true)?;
        s.bind(&SocketAddr::from((Ipv4Addr::UNSPECIFIED, govee::REPLY_PORT)).into())?;
        s.set_read_timeout(Some(Duration::from_millis(400)))?;
        Ok(s.into())
    })();
    let Ok(inbox) = inbox else { return };
    let scan = br#"{"msg":{"cmd":"scan","data":{"account_topic":"reserve"}}}"#;
    let socks = sockets_per_network(4);
    let group = SocketAddrV4::new(Ipv4Addr::new(239, 255, 255, 250), govee::SCAN_PORT);
    let end = Instant::now() + Duration::from_secs(4);
    let mut buf = vec![0u8; 2048];
    for round in 0.. {
        if Instant::now() >= end {
            break;
        }
        if round < 3 {
            for s in &socks {
                let _ = s.send_to(scan, group);
            }
        }
        if let Ok((n, from)) = inbox.recv_from(&mut buf) {
            if let Ok(v) = serde_json::from_slice::<Value>(&buf[..n]) {
                let d = &v["msg"]["data"];
                if d.is_object() {
                    let ip = d["ip"].as_str().map(String::from).unwrap_or_else(|| from.ip().to_string());
                    found(format!("g:{ip}"), format!("Govee {}", d["sku"].as_str().unwrap_or("")), "govee");
                }
            }
        }
    }
}

/// mDNS for _wled._tcp, _hue._tcp and _esphomelib._tcp. Queries go from a random port, so the lights
/// answer straight to it ("legacy unicast", RFC 6762 6.7).
fn mdns(found: &Found) {
    let q = mdns_query(&["_wled._tcp.local", "_hue._tcp.local", "_esphomelib._tcp.local"]);
    multicast_search(SocketAddrV4::new(Ipv4Addr::new(224, 0, 0, 251), 5353), &q, 255, |data, from| {
        if let (Some((kind, name)), SocketAddr::V4(f)) = (mdns_answer(data), from) {
            found(format!("{}{}", if kind == "hue" { "hb:" } else { "" }, f.ip()), name, kind);
        }
    });
}

fn mdns_query(names: &[&str]) -> Vec<u8> {
    let mut o = vec![0, 0, 0, 0, 0, names.len() as u8, 0, 0, 0, 0, 0, 0];
    for n in names {
        for label in n.split('.') {
            o.push(label.len() as u8);
            o.extend_from_slice(label.as_bytes());
        }
        o.extend_from_slice(&[0, 0, 12, 0, 1]); // type PTR, class IN
    }
    o
}

/// (kind, instance name) from the first PTR answer of a known service.
pub fn mdns_answer(d: &[u8]) -> Option<(&'static str, String)> {
    if d.len() < 12 {
        return None;
    }
    let qd = u16::from_be_bytes([d[4], d[5]]) as usize;
    let an = u16::from_be_bytes([d[6], d[7]]) as usize;
    let mut at = 12usize;
    for _ in 0..qd {
        read_name(d, &mut at);
        at += 4;
    }
    for _ in 0..an {
        if at + 10 > d.len() {
            break;
        }
        let name = read_name(d, &mut at);
        if at + 10 > d.len() {
            break;
        }
        let typ = u16::from_be_bytes([d[at], d[at + 1]]);
        let rdlen = u16::from_be_bytes([d[at + 8], d[at + 9]]) as usize;
        let rd = at + 10;
        at = rd + rdlen;
        if typ != 12 {
            continue;
        }
        let lower = name.to_lowercase();
        let kind = if lower.starts_with("_wled._tcp") {
            "wled"
        } else if lower.starts_with("_hue._tcp") {
            "hue"
        } else if lower.starts_with("_esphomelib._tcp") {
            "esphome"
        } else {
            continue;
        };
        let mut p = rd;
        let target = read_name(d, &mut p);
        let inst = target.split('.').next().filter(|s| !s.is_empty()).unwrap_or(&target).to_string();
        return Some((kind, inst));
    }
    None
}

/// A DNS name with compression pointers; moves `at` past it.
fn read_name(d: &[u8], at: &mut usize) -> String {
    let mut parts: Vec<String> = Vec::new();
    let mut pos = *at;
    let mut jumped = false;
    let mut jumps = 0;
    while pos < d.len() && jumps < 20 {
        let l = d[pos] as usize;
        if l == 0 {
            pos += 1;
            break;
        }
        if l & 0xC0 == 0xC0 {
            if pos + 1 >= d.len() {
                break;
            }
            if !jumped {
                *at = pos + 2;
            }
            jumped = true;
            pos = (l & 0x3F) << 8 | d[pos + 1] as usize;
            jumps += 1;
            continue;
        }
        let end = (pos + 1 + l).min(d.len());
        parts.push(String::from_utf8_lossy(&d[pos + 1..end]).into_owned());
        pos += l + 1;
    }
    if !jumped {
        *at = pos;
    }
    parts.join(".")
}

/// Troubleshooting from a console: LedSync.exe --scan
pub fn diagnose() {
    for n in netif::all() {
        println!("IF {} {}/{}", n.name, n.ip, n.prefix);
    }
    println!("used: {:?}", netif::networks());
    let hosts = netif::local_hosts();
    println!("hosts to probe: {}", hosts.len());
    let t0 = Instant::now();
    let (tx, rx) = std::sync::mpsc::channel();
    run(move |k, n, kind| println!("FOUND {k} = {n} [{kind}] after {} ms", t0.elapsed().as_millis()), move || {
        let _ = tx.send(());
    });
    let _ = rx.recv();
    println!("done after {} ms", t0.elapsed().as_millis());
}

#[cfg(test)]
mod tests {
    #[test]
    fn mdns_ptr() {
        // answer: _wled._tcp.local PTR wled-abc._wled._tcp.local
        let mut d = vec![0, 0, 0x84, 0, 0, 0, 0, 1, 0, 0, 0, 0];
        for l in ["_wled", "_tcp", "local"] {
            d.push(l.len() as u8);
            d.extend_from_slice(l.as_bytes());
        }
        d.push(0);
        d.extend_from_slice(&[0, 12, 0, 1, 0, 0, 0, 120]);
        let rd = [8u8].iter().copied().chain(*b"wled-abc").chain([0xC0, 12]).collect::<Vec<u8>>();
        d.extend_from_slice(&(rd.len() as u16).to_be_bytes());
        d.extend_from_slice(&rd);
        assert_eq!(super::mdns_answer(&d), Some(("wled", "wled-abc".to_string())));
    }
}

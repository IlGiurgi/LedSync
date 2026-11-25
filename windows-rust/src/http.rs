// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 LedSync contributors
//! A tiny HTTP/1.1 client for the lights' local APIs (WLED, Hue, ESP boards): plain TCP, no TLS,
//! lenient with the small web servers on ESP chips, and with a hard timeout on every step.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::time::Duration;

pub struct Reply {
    pub status: u16,
    pub body: String,
}

fn split_url(url: &str) -> Result<(String, String), String> {
    let rest = url.strip_prefix("http://").ok_or("only http:// is supported")?;
    let (host, path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, "/"),
    };
    Ok((host.to_string(), path.to_string()))
}

fn addr(host: &str) -> Result<SocketAddr, String> {
    let with_port = if host.contains(':') { host.to_string() } else { format!("{host}:80") };
    with_port.to_socket_addrs().map_err(|e| e.to_string())?.next().ok_or_else(|| format!("{host}: unknown address"))
}

/// Any request; returns status and body (also for 404 & co.).
pub fn request(method: &str, url: &str, body: Option<&str>, timeout_ms: u64) -> Result<Reply, String> {
    let (host, path) = split_url(url)?;
    let t = Duration::from_millis(timeout_ms.max(100));
    let mut s = TcpStream::connect_timeout(&addr(&host)?, t).map_err(|e| e.to_string())?;
    let _ = s.set_read_timeout(Some(t + Duration::from_millis(2000)));
    let _ = s.set_write_timeout(Some(t));
    let mut req = format!("{method} {path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\nAccept: */*\r\nUser-Agent: LedSync\r\n");
    if let Some(b) = body {
        req.push_str(&format!("Content-Type: application/json\r\nContent-Length: {}\r\n", b.len()));
    }
    req.push_str("\r\n");
    if let Some(b) = body {
        req.push_str(b);
    }
    s.write_all(req.as_bytes()).map_err(|e| e.to_string())?;
    let mut raw = Vec::new();
    let mut buf = [0u8; 8192];
    loop {
        match s.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                raw.extend_from_slice(&buf[..n]);
                if raw.len() > 4 << 20 {
                    break;
                }
                if complete(&raw) {
                    break;
                }
            }
            Err(e) => {
                if raw.is_empty() {
                    return Err(e.to_string());
                }
                break;
            }
        }
    }
    parse(&raw)
}

/// True once headers and a Content-Length body (or the final chunk) have arrived.
fn complete(raw: &[u8]) -> bool {
    let Some(end) = find(raw, b"\r\n\r\n") else { return false };
    let head = String::from_utf8_lossy(&raw[..end]).to_ascii_lowercase();
    let body = &raw[end + 4..];
    if let Some(len) = header(&head, "content-length").and_then(|v| v.parse::<usize>().ok()) {
        return body.len() >= len;
    }
    if header(&head, "transfer-encoding").is_some_and(|v| v.contains("chunked")) {
        return body.ends_with(b"0\r\n\r\n");
    }
    false
}

fn header<'a>(head: &'a str, name: &str) -> Option<&'a str> {
    head.lines().skip(1).find_map(|l| {
        let (k, v) = l.split_once(':')?;
        (k.trim() == name).then(|| v.trim())
    })
}

fn find(h: &[u8], n: &[u8]) -> Option<usize> {
    h.windows(n.len()).position(|w| w == n)
}

fn parse(raw: &[u8]) -> Result<Reply, String> {
    let end = find(raw, b"\r\n\r\n").ok_or("incomplete answer")?;
    let head = String::from_utf8_lossy(&raw[..end]).to_string();
    let status = head.split_whitespace().nth(1).and_then(|s| s.parse().ok()).ok_or("not an HTTP answer")?;
    let mut body = raw[end + 4..].to_vec();
    let lower = head.to_ascii_lowercase();
    if header(&lower, "transfer-encoding").is_some_and(|v| v.contains("chunked")) {
        body = dechunk(&body);
    } else if let Some(len) = header(&lower, "content-length").and_then(|v| v.parse::<usize>().ok()) {
        body.truncate(len);
    }
    Ok(Reply { status, body: String::from_utf8_lossy(&body).into_owned() })
}

fn dechunk(mut b: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    while let Some(eol) = find(b, b"\r\n") {
        let size_txt = String::from_utf8_lossy(&b[..eol]);
        let Ok(size) = usize::from_str_radix(size_txt.split(';').next().unwrap_or("").trim(), 16) else { break };
        if size == 0 {
            break;
        }
        let start = eol + 2;
        let stop = (start + size).min(b.len());
        out.extend_from_slice(&b[start..stop]);
        b = &b[(stop + 2).min(b.len())..];
    }
    out
}

/// GET that fails on HTTP errors (like Java's getInputStream).
pub fn get(url: &str, timeout_ms: u64) -> Result<String, String> {
    let r = request("GET", url, None, timeout_ms)?;
    if r.status >= 400 {
        return Err(format!("HTTP {}", r.status));
    }
    Ok(r.body)
}

/// Body of any answer, also of errors like 404 (some ESP firmwares are recognised by their error page).
pub fn get_any_status(url: &str, timeout_ms: u64) -> Result<String, String> {
    Ok(request("GET", url, None, timeout_ms)?.body)
}

pub fn post(url: &str, json: &str) -> Result<String, String> {
    let r = request("POST", url, Some(json), 3000)?;
    if r.status != 200 {
        return Err(format!("HTTP {}", r.status));
    }
    Ok(r.body)
}

pub fn put(url: &str, json: &str, timeout_ms: u64) -> Result<String, String> {
    let r = request("PUT", url, Some(json), timeout_ms)?;
    if r.status >= 400 {
        return Err(format!("HTTP {}", r.status));
    }
    Ok(r.body)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chunked_and_404() {
        let raw = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n5\r\nhello\r\n6\r\n world\r\n0\r\n\r\n";
        assert!(complete(raw));
        assert_eq!(parse(raw).unwrap().body, "hello world");
        let raw = b"HTTP/1.1 404 Not Found\r\nContent-Type: text/plain\r\n\r\nRequested a non-existing page";
        let r = parse(raw).unwrap();
        assert_eq!((r.status, r.body.as_str()), (404, "Requested a non-existing page"));
    }
}

// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 LedSync contributors
//! The PC's IPv4 addresses on real networks. Virtual adapters (VirtualBox, Hyper-V/WSL, VMware, VPNs)
//! have no lights behind them and Windows often sends multicast through one of them, so they are skipped.

use std::net::Ipv4Addr;

#[derive(Clone, Debug)]
pub struct Net {
    pub name: String,
    pub ip: Ipv4Addr,
    pub prefix: u8,
}

fn is_virtual(text: &str) -> bool {
    let n = text.to_lowercase();
    ["virtual", "vmware", "hyper-v", "vethernet", "wsl", "tap-", "vpn", "loopback", "tailscale", "zerotier", "wireguard"]
        .iter()
        .any(|w| n.contains(w))
}

pub fn networks() -> Vec<Net> {
    all().into_iter().filter(|n| !is_virtual(&n.name) && !n.ip.is_loopback() && !n.ip.is_link_local()).collect()
}

/// Every adapter with an IPv4 address, for the diagnostic.
#[cfg(windows)]
pub fn all() -> Vec<Net> {
    use windows_sys::Win32::NetworkManagement::IpHelper::*;
    use windows_sys::Win32::Networking::WinSock::{AF_INET, SOCKADDR_IN};
    let mut out = Vec::new();
    let mut size: u32 = 32 * 1024;
    let mut buf: Vec<u64> = Vec::new();
    for _ in 0..3 {
        buf = vec![0u64; size as usize / 8 + 1];
        let r = unsafe {
            GetAdaptersAddresses(AF_INET as u32, GAA_FLAG_SKIP_ANYCAST | GAA_FLAG_SKIP_MULTICAST | GAA_FLAG_SKIP_DNS_SERVER,
                std::ptr::null(), buf.as_mut_ptr() as *mut IP_ADAPTER_ADDRESSES_LH, &mut size)
        };
        if r == 0 {
            break;
        }
        if r != 111 {
            return out; // not ERROR_BUFFER_OVERFLOW
        }
    }
    let wide = |p: *const u16| -> String {
        if p.is_null() {
            return String::new();
        }
        let len = (0..).take_while(|&i| unsafe { *p.add(i) } != 0).count();
        String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(p, len) })
    };
    let mut a = buf.as_ptr() as *const IP_ADAPTER_ADDRESSES_LH;
    while !a.is_null() {
        let ad = unsafe { &*a };
        // 1 = IfOperStatusUp, 24 = IF_TYPE_SOFTWARE_LOOPBACK
        if ad.OperStatus == 1 && ad.IfType != 24 {
            let mac = &ad.PhysicalAddress[..(ad.PhysicalAddressLength as usize).min(8)];
            // VirtualBox, VMware and Hyper-V adapters by their MAC prefix, whatever Windows calls them
            let virt_mac = mac.len() >= 3 && matches!([mac[0], mac[1], mac[2]], [0x0A, 0x00, 0x27] | [0x00, 0x50, 0x56] | [0x00, 0x0C, 0x29] | [0x00, 0x15, 0x5D] | [0x00, 0x05, 0x69]);
            let name = format!("{} | {}{}", wide(ad.FriendlyName), wide(ad.Description), if virt_mac { " | virtual MAC" } else { "" });
            let mut u = ad.FirstUnicastAddress;
            while !u.is_null() {
                let ua = unsafe { &*u };
                let sa = ua.Address.lpSockaddr;
                if !sa.is_null() && unsafe { (*sa).sa_family } == AF_INET {
                    let sin = unsafe { &*(sa as *const SOCKADDR_IN) };
                    let ip = Ipv4Addr::from(u32::from_be(unsafe { sin.sin_addr.S_un.S_addr }));
                    out.push(Net { name: name.clone(), ip, prefix: ua.OnLinkPrefixLength });
                }
                u = ua.Next;
            }
        }
        a = ad.Next;
    }
    out
}

#[cfg(not(windows))]
pub fn all() -> Vec<Net> {
    if_addrs::get_if_addrs()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|i| match i.addr {
            if_addrs::IfAddr::V4(v) => Some(Net { name: i.name, ip: v.ip, prefix: v.prefixlen }),
            _ => None,
        })
        .collect()
}

/// Every address of the PC's local networks (at most a /22 each), skipping the PC itself.
pub fn local_hosts() -> Vec<Ipv4Addr> {
    let mut out: Vec<Ipv4Addr> = Vec::new();
    for n in networks() {
        let prefix = n.prefix.clamp(22, 30) as u32;
        let ip = u32::from(n.ip);
        let mask = if prefix == 0 { 0 } else { u32::MAX << (32 - prefix) };
        let net = ip & mask;
        let size = 1u32 << (32 - prefix);
        for i in 1..size - 1 {
            let h = net + i;
            if h != ip && !out.contains(&Ipv4Addr::from(h)) {
                out.push(Ipv4Addr::from(h));
            }
        }
    }
    out
}

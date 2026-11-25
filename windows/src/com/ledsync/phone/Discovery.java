// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 LedSync contributors
package com.ledsync.phone;

import org.json.JSONObject;

import java.net.Inet4Address;
import java.net.InetAddress;
import java.net.InterfaceAddress;
import java.net.NetworkInterface;
import java.util.ArrayList;
import java.util.Collections;
import java.util.LinkedHashSet;
import java.util.List;
import java.util.Set;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.TimeUnit;

/**
 * Finds lights on the home network: WLED and Philips Hue bridges by asking every address of the local
 * network (works on any router, no mDNS needed), Yeelight and Govee with their own LAN discovery.
 * Results are reported as they arrive: key ("ip" WLED, "hb:ip" Hue bridge, "y:ip", "g:ip") and name.
 */
final class Discovery {
    private Discovery() { }

    static void run(Found foundCb, Runnable done) {
        long t0 = System.currentTimeMillis();
        // every result also goes to the log (%APPDATA%\LedSync\log.txt), to understand searches that find nothing
        java.util.Set<String> seen = java.util.concurrent.ConcurrentHashMap.newKeySet();
        Found found = (k, n, kind) -> {
            if (!seen.add(k)) return;   // the first answer has the best name (mDNS / SSDP before the address scan)
            System.out.println("search: found " + k + " (" + n + ", " + kind + ") after " + (System.currentTimeMillis() - t0) + " ms");
            foundCb.accept(k, n, kind);
        };
        Thread t = new Thread(() -> {
            System.out.println("search: probing " + localHosts().size() + " addresses on " + localAddresses());
            ExecutorService pool = Executors.newFixedThreadPool(64);
            pool.submit(() -> yeelight(found));
            pool.submit(() -> govee(found));
            pool.submit(() -> mdns(found));
            for (String host : localHosts()) {
                pool.submit(() -> probe(host, found));
            }
            pool.shutdown();
            try { pool.awaitTermination(30, TimeUnit.SECONDS); } catch (InterruptedException ignored) { }
            pool.shutdownNow();
            System.out.println("search: done after " + (System.currentTimeMillis() - t0) + " ms");
            done.run();
        }, "discovery");
        t.setDaemon(true);
        t.start();
    }

    private static boolean open(String host, int port) {
        try (java.net.Socket s = new java.net.Socket()) {
            s.connect(new java.net.InetSocketAddress(host, port), 600);
            return true;
        } catch (Exception e) {
            return false;
        }
    }

    private static void probe(String host, Found found) {
        // Yeelight with "LAN Control" on listens on TCP 55443: found even when its multicast answer gets lost
        if (open(host, 55443)) found.accept("y:" + host, "Yeelight", "yeelight");
        // ESPHome's native API: its "wled" light effect then takes the same realtime packets as WLED
        if (open(host, 6053)) found.accept(host, "ESPHome", "esphome");
        if (!open(host, 80)) return;
        JSONObject info = Wled.info(host, 1500);
        if (info != null) {
            found.accept(host, info.optString("name", "WLED"), "wled");
            return;
        }
        try {
            String body = Wled.getAnyStatus("http://" + host + "/json/info", 1500);
            // ESP boards with their own firmware (e.g. a word clock fed by LedSync) answer like the Arduino web server
            if (body.startsWith("Requested a non-existing page")) { found.accept(host, "ESP", "esp"); return; }
        } catch (Exception ignored) { }
        try {
            JSONObject cfg = new JSONObject(Wled.get("http://" + host + "/api/config", 1500));
            if (cfg.has("bridgeid")) found.accept("hb:" + host, cfg.optString("name", "Philips Hue"), "hue");
        } catch (Exception ignored) { }
    }

    /** A light found: key as stored in the device list, a name, and its kind (wled, esphome, esp, yeelight, govee, hue). */
    interface Found {
        void accept(String key, String name, String kind);
    }

    /**
     * Sockets bound to each of the PC's real network addresses. Windows sends multicast through just one
     * adapter, often a virtual one (VirtualBox, Hyper-V/WSL), so every search is sent on each network.
     */
    private static List<java.net.MulticastSocket> socketsPerNetwork() {
        List<java.net.MulticastSocket> socks = new ArrayList<>();
        for (InetAddress local : localAddresses()) {
            try {
                java.net.MulticastSocket s = new java.net.MulticastSocket(new java.net.InetSocketAddress(local, 0));
                s.setTimeToLive(4);
                s.setSoTimeout(200);
                socks.add(s);
            } catch (Exception ignored) { }
        }
        return socks;
    }

    /** Yeelight SSDP (239.255.255.250:1982), answered to the asking socket. */
    static void yeelight(Found found) {
        byte[] msg = ("M-SEARCH * HTTP/1.1\r\nHOST: 239.255.255.250:1982\r\nMAN: \"ssdp:discover\"\r\nST: wifi_bulb\r\n")
                .getBytes(java.nio.charset.StandardCharsets.US_ASCII);
        List<java.net.MulticastSocket> socks = socketsPerNetwork();
        try {
            InetAddress group = InetAddress.getByName("239.255.255.250");
            long end = System.currentTimeMillis() + 4000;
            int round = 0;
            byte[] buf = new byte[2048];
            while (System.currentTimeMillis() < end) {
                if (round++ < 3) for (java.net.DatagramSocket s : socks) {
                    try { s.send(new java.net.DatagramPacket(msg, msg.length, group, 1982)); } catch (Exception ignored) { }
                }
                for (java.net.DatagramSocket s : socks) {
                    try {
                        java.net.DatagramPacket p = new java.net.DatagramPacket(buf, buf.length);
                        s.receive(p);
                        String reply = new String(p.getData(), 0, p.getLength(), java.nio.charset.StandardCharsets.US_ASCII);
                        String loc = YeelightLink.header(reply, "Location");
                        if (loc == null || !loc.startsWith("yeelight://")) continue;
                        String host = loc.substring("yeelight://".length()).split(":")[0];
                        String name = YeelightLink.header(reply, "name");
                        String model = YeelightLink.header(reply, "model");
                        found.accept("y:" + host, name != null && !name.isEmpty() ? name : "Yeelight " + (model != null ? model : ""), "yeelight");
                    } catch (Exception ignored) { }
                }
            }
        } catch (Exception ignored) {
        } finally {
            for (java.net.DatagramSocket s : socks) s.close();
        }
    }

    /** Govee LAN API: "scan" to 239.255.255.250:4001 on every network, answers arrive on port 4002. */
    static void govee(Found found) {
        byte[] scan = "{\"msg\":{\"cmd\":\"scan\",\"data\":{\"account_topic\":\"reserve\"}}}".getBytes(java.nio.charset.StandardCharsets.UTF_8);
        List<java.net.MulticastSocket> socks = socketsPerNetwork();
        try (java.net.DatagramSocket in = new java.net.DatagramSocket(null)) {
            in.setReuseAddress(true);
            in.bind(new java.net.InetSocketAddress(GoveeLink.REPLY_PORT));
            in.setSoTimeout(400);
            InetAddress group = InetAddress.getByName("239.255.255.250");
            long end = System.currentTimeMillis() + 4000;
            int round = 0;
            byte[] buf = new byte[2048];
            while (System.currentTimeMillis() < end) {
                if (round++ < 3) for (java.net.DatagramSocket s : socks) {
                    try { s.send(new java.net.DatagramPacket(scan, scan.length, group, GoveeLink.SCAN_PORT)); } catch (Exception ignored) { }
                }
                try {
                    java.net.DatagramPacket p = new java.net.DatagramPacket(buf, buf.length);
                    in.receive(p);
                    JSONObject data = new JSONObject(new String(p.getData(), 0, p.getLength(), java.nio.charset.StandardCharsets.UTF_8))
                            .getJSONObject("msg").getJSONObject("data");
                    found.accept("g:" + data.optString("ip", p.getAddress().getHostAddress()), "Govee " + data.optString("sku", ""), "govee");
                } catch (Exception ignored) { }
            }
        } catch (Exception ignored) {
        } finally {
            for (java.net.DatagramSocket s : socks) s.close();
        }
    }

    /**
     * mDNS, like the phone app: asks for _wled._tcp and _hue._tcp on every network the PC is on. Queries go
     * from a random port, so the lights answer straight to it ("legacy unicast", RFC 6762 6.7).
     */
    static void mdns(Found found) {
        byte[] q = mdnsQuery("_wled._tcp.local", "_hue._tcp.local", "_esphomelib._tcp.local");
        List<java.net.MulticastSocket> socks = socketsPerNetwork();
        try {
            InetAddress group = InetAddress.getByName("224.0.0.251");
            for (java.net.MulticastSocket s : socks) s.setTimeToLive(255);
            long end = System.currentTimeMillis() + 4000;
            int round = 0;
            byte[] buf = new byte[9000];
            while (System.currentTimeMillis() < end) {
                if (round++ < 3) for (java.net.DatagramSocket s : socks) {
                    try { s.send(new java.net.DatagramPacket(q, q.length, group, 5353)); } catch (Exception ignored) { }
                }
                for (java.net.DatagramSocket s : socks) {
                    try {
                        java.net.DatagramPacket p = new java.net.DatagramPacket(buf, buf.length);
                        s.receive(p);
                        String[] r = mdnsAnswer(p.getData(), p.getLength());
                        if (r != null && p.getAddress() instanceof Inet4Address)
                            found.accept((r[0].equals("hue") ? "hb:" : "") + p.getAddress().getHostAddress(), r[1], r[0]);
                    } catch (Exception ignored) { }
                }
            }
        } catch (Exception ignored) {
        } finally {
            for (java.net.DatagramSocket s : socks) s.close();
        }
    }

    private static byte[] mdnsQuery(String... names) {
        java.io.ByteArrayOutputStream o = new java.io.ByteArrayOutputStream();
        o.writeBytes(new byte[]{0, 0, 0, 0, 0, (byte) names.length, 0, 0, 0, 0, 0, 0});
        for (String n : names) {
            for (String label : n.split("\\.")) {
                o.write(label.length());
                o.writeBytes(label.getBytes(java.nio.charset.StandardCharsets.US_ASCII));
            }
            o.writeBytes(new byte[]{0, 0, 12, 0, 1});   // type PTR, class IN
        }
        return o.toByteArray();
    }

    /** {"wled" or "hue", instance name} from the first PTR answer, or null. */
    static String[] mdnsAnswer(byte[] d, int len) {
        int qd = (d[4] & 255) << 8 | (d[5] & 255);
        int an = (d[6] & 255) << 8 | (d[7] & 255);
        int[] at = {12};
        for (int i = 0; i < qd; i++) { readName(d, len, at); at[0] += 4; }
        for (int i = 0; i < an && at[0] < len; i++) {
            String name = readName(d, len, at);
            int type = (d[at[0]] & 255) << 8 | (d[at[0] + 1] & 255);
            int rdlen = (d[at[0] + 8] & 255) << 8 | (d[at[0] + 9] & 255);
            int rd = at[0] + 10;
            at[0] = rd + rdlen;
            if (type != 12) continue;
            String lower = name.toLowerCase();
            String kind = lower.startsWith("_wled._tcp") ? "wled" : lower.startsWith("_hue._tcp") ? "hue"
                    : lower.startsWith("_esphomelib._tcp") ? "esphome" : null;
            if (kind == null) continue;
            int[] p = {rd};
            String target = readName(d, len, p);
            int dot = target.indexOf('.');
            return new String[]{kind, dot > 0 ? target.substring(0, dot) : target};
        }
        return null;
    }

    /** A DNS name with compression pointers; moves at[0] past it. */
    private static String readName(byte[] d, int len, int[] at) {
        StringBuilder sb = new StringBuilder();
        int pos = at[0], jumps = 0;
        boolean jumped = false;
        while (pos < len && jumps < 20) {
            int l = d[pos] & 255;
            if (l == 0) { pos++; break; }
            if ((l & 0xC0) == 0xC0) {
                if (!jumped) at[0] = pos + 2;
                jumped = true;
                pos = (l & 0x3F) << 8 | (d[pos + 1] & 255);
                jumps++;
                continue;
            }
            if (sb.length() > 0) sb.append('.');
            sb.append(new String(d, pos + 1, Math.min(l, len - pos - 1), java.nio.charset.StandardCharsets.UTF_8));
            pos += l + 1;
        }
        if (!jumped) at[0] = pos;
        return sb.toString();
    }

    /** IPv4 addresses of the PC on real networks (same filter as {@link #localHosts}). */
    static List<InetAddress> localAddresses() {
        List<InetAddress> out = new ArrayList<>();
        try {
            for (NetworkInterface ni : Collections.list(NetworkInterface.getNetworkInterfaces())) {
                if (!usable(ni)) continue;
                for (InterfaceAddress ia : ni.getInterfaceAddresses())
                    if (ia.getAddress() instanceof Inet4Address && !ia.getAddress().isLinkLocalAddress()) out.add(ia.getAddress());
            }
        } catch (Exception ignored) { }
        return out;
    }

    private static boolean usable(NetworkInterface ni) throws java.net.SocketException {
        if (!ni.isUp() || ni.isLoopback() || ni.isVirtual()) return false;
        String n = (ni.getDisplayName() + " " + ni.getName()).toLowerCase();
        // virtual adapters of VirtualBox / Hyper-V / VMware / WSL / VPNs have no lights behind them
        return !(n.contains("virtual") || n.contains("vmware") || n.contains("hyper-v") || n.contains("vethernet")
                || n.contains("wsl") || n.contains("tap-") || n.contains("vpn"));
    }

    /** Troubleshooting from a console (LedSync.exe has none): java -cp app\\* com.ledsync.phone.DesktopMain --scan */
    static void diagnose() throws Exception {
        for (NetworkInterface ni : Collections.list(NetworkInterface.getNetworkInterfaces())) {
            System.out.println("IF " + ni.getName() + " | " + ni.getDisplayName() + " up=" + ni.isUp() + " loop=" + ni.isLoopback()
                    + " virt=" + ni.isVirtual());
            for (InterfaceAddress ia : ni.getInterfaceAddresses()) System.out.println("    " + ia.getAddress() + "/" + ia.getNetworkPrefixLength());
        }
        List<String> hosts = localHosts();
        System.out.println("hosts to probe: " + hosts.size() + (hosts.isEmpty() ? "" : " first=" + hosts.get(0) + " last=" + hosts.get(hosts.size() - 1)));
        long t0 = System.currentTimeMillis();
        java.util.concurrent.CountDownLatch done = new java.util.concurrent.CountDownLatch(1);
        run((k, n, kind) -> System.out.println("FOUND " + k + " = " + n + " [" + kind + "] after " + (System.currentTimeMillis() - t0) + " ms"), done::countDown);
        done.await();
        System.out.println("done after " + (System.currentTimeMillis() - t0) + " ms");
    }

    /** Every address of the PC's local IPv4 networks (largest /22 each), skipping the PC itself. */
    static List<String> localHosts() {
        Set<String> out = new LinkedHashSet<>();
        try {
            for (NetworkInterface ni : Collections.list(NetworkInterface.getNetworkInterfaces())) {
                if (!usable(ni)) continue;
                for (InterfaceAddress ia : ni.getInterfaceAddresses()) {
                    if (!(ia.getAddress() instanceof Inet4Address)) continue;
                    if (ia.getAddress().isLinkLocalAddress()) continue;
                    int prefix = Math.min(30, Math.max(ia.getNetworkPrefixLength(), 22));
                    byte[] a = ia.getAddress().getAddress();
                    int ip = (a[0] & 255) << 24 | (a[1] & 255) << 16 | (a[2] & 255) << 8 | (a[3] & 255);
                    int mask = prefix == 0 ? 0 : -1 << (32 - prefix);
                    int net = ip & mask, size = 1 << (32 - prefix);
                    for (int i = 1; i < size - 1; i++) {
                        int h = net + i;
                        if (h == ip) continue;
                        out.add(((h >>> 24) & 255) + "." + ((h >>> 16) & 255) + "." + ((h >>> 8) & 255) + "." + (h & 255));
                    }
                }
            }
        } catch (Exception ignored) { }
        return new ArrayList<>(out);
    }

}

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
import java.util.Map;
import java.util.Set;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.TimeUnit;
import java.util.function.BiConsumer;

/**
 * Finds lights on the home network: WLED and Philips Hue bridges by asking every address of the local
 * network (works on any router, no mDNS needed), Yeelight and Govee with their own LAN discovery.
 * Results are reported as they arrive: key ("ip" WLED, "hb:ip" Hue bridge, "y:ip", "g:ip") and name.
 */
final class Discovery {
    private Discovery() { }

    static void run(BiConsumer<String, String> found, Runnable done) {
        Thread t = new Thread(() -> {
            ExecutorService pool = Executors.newFixedThreadPool(64);
            pool.submit(() -> {
                for (Map.Entry<String, String> e : YeelightLink.discover(4000).entrySet()) found.accept("y:" + e.getKey(), e.getValue());
            });
            pool.submit(() -> {
                for (Map.Entry<String, String> e : GoveeLink.discover(4000).entrySet()) found.accept("g:" + e.getKey(), e.getValue());
            });
            for (String host : localHosts()) {
                pool.submit(() -> probe(host, found));
            }
            pool.shutdown();
            try { pool.awaitTermination(30, TimeUnit.SECONDS); } catch (InterruptedException ignored) { }
            pool.shutdownNow();
            done.run();
        }, "discovery");
        t.setDaemon(true);
        t.start();
    }

    private static void probe(String host, BiConsumer<String, String> found) {
        try {
            // a quick TCP connect to port 80 first: most addresses are empty and fail fast
            try (java.net.Socket s = new java.net.Socket()) {
                s.connect(new java.net.InetSocketAddress(host, 80), 600);
            }
        } catch (Exception e) {
            return;
        }
        JSONObject info = Wled.info(host, 1500);
        if (info != null) {
            found.accept(host, info.optString("name", "WLED"));
            return;
        }
        try {
            JSONObject cfg = new JSONObject(Wled.get("http://" + host + "/api/config", 1500));
            if (cfg.has("bridgeid")) found.accept("hb:" + host, cfg.optString("name", "Philips Hue"));
        } catch (Exception ignored) { }
    }

    /** Every address of the PC's local IPv4 networks (largest /22 each), skipping the PC itself. */
    static List<String> localHosts() {
        Set<String> out = new LinkedHashSet<>();
        try {
            for (NetworkInterface ni : Collections.list(NetworkInterface.getNetworkInterfaces())) {
                if (!ni.isUp() || ni.isLoopback() || ni.isVirtual()) continue;
                String n = (ni.getDisplayName() + " " + ni.getName()).toLowerCase();
                // virtual adapters of VirtualBox / Hyper-V / VMware / WSL / VPNs have no lights behind them
                if (n.contains("virtual") || n.contains("vmware") || n.contains("hyper-v") || n.contains("vethernet")
                        || n.contains("wsl") || n.contains("tap") || n.contains("vpn")) continue;
                for (InterfaceAddress ia : ni.getInterfaceAddresses()) {
                    if (!(ia.getAddress() instanceof Inet4Address)) continue;
                    if (ia.getAddress().isLinkLocalAddress()) continue;
                    int prefix = Math.max(ia.getNetworkPrefixLength(), 22);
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

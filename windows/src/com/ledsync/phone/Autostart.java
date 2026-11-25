// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 LedSync contributors
package com.ledsync.phone;

/** "Start with Windows": a value in HKCU\...\Run that opens LedSync next to the clock (--tray). */
final class Autostart {
    private Autostart() { }

    private static final String KEY = "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Run";
    private static final String NAME = "LedSync";

    static boolean available() {
        return System.getProperty("ledsync.exe") != null;
    }

    static boolean isOn() {
        if (!available()) return false;
        return run("reg", "query", KEY, "/v", NAME) == 0;
    }

    static boolean set(boolean on) {
        if (!available()) return false;
        if (on) return run("reg", "add", KEY, "/v", NAME, "/t", "REG_SZ", "/d",
                // the inner quotes are escaped so Windows passes them on to reg.exe: "C:\path with spaces\LedSync.exe" --tray
                "\\\"" + System.getProperty("ledsync.exe") + "\\\" --tray", "/f") == 0;
        return !isOn() || run("reg", "delete", KEY, "/v", NAME, "/f") == 0;
    }

    private static int run(String... cmd) {
        try {
            Process p = new ProcessBuilder(cmd).redirectErrorStream(true).start();
            p.getInputStream().readAllBytes();
            return p.waitFor();
        } catch (Exception e) {
            return -1;
        }
    }
}

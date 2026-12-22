// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 LedSync contributors
package com.ledsync.phone;

import org.json.JSONObject;

import java.io.File;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.StandardCopyOption;

/**
 * Settings of the Windows version, in %APPDATA%\LedSync\settings.json. Same keys as the Android app's
 * SharedPreferences, so both versions read their settings the same way. Every change is written at once
 * (through a temporary file, so a crash never leaves half a file).
 */
final class Prefs {
    static final File DIR = new File(System.getenv("APPDATA") != null ? System.getenv("APPDATA")
            : System.getProperty("user.home"), "LedSync");
    private final File file = new File(DIR, "settings.json");
    private JSONObject data;

    Prefs() {
        try {
            data = new JSONObject(new String(Files.readAllBytes(file.toPath()), StandardCharsets.UTF_8));
        } catch (Exception e) {
            data = new JSONObject();
        }
    }

    synchronized int getInt(String k, int def) { return data.optInt(k, def); }
    synchronized boolean getBool(String k, boolean def) { return data.optBoolean(k, def); }
    synchronized String getString(String k, String def) { return data.optString(k, def); }
    synchronized boolean has(String k) { return data.has(k); }

    synchronized Prefs put(String k, Object v) {
        data.put(k, v);
        save();
        return this;
    }

    synchronized Prefs remove(String k) {
        data.remove(k);
        save();
        return this;
    }

    private void save() {
        try {
            DIR.mkdirs();
            File tmp = new File(DIR, "settings.json.tmp");
            Files.write(tmp.toPath(), data.toString(1).getBytes(StandardCharsets.UTF_8));
            Files.move(tmp.toPath(), file.toPath(), StandardCopyOption.REPLACE_EXISTING, StandardCopyOption.ATOMIC_MOVE);
        } catch (Exception e) {
            System.err.println("settings not saved: " + e);
        }
    }
}

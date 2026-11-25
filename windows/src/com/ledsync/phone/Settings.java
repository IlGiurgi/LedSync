// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 LedSync contributors
package com.ledsync.phone;

import org.json.JSONArray;
import org.json.JSONObject;

import java.util.HashMap;
import java.util.Iterator;
import java.util.LinkedHashMap;
import java.util.Map;

/** Loads {@link Tuning} and the device list from {@link Prefs} and saves them back (same keys as on Android). */
final class Settings {
    final Prefs prefs;
    /** key -> "name|ledCount". Keys: "192.168.1.50" = WLED, "y:ip" Yeelight, "g:ip" Govee, "h:bridge#light" Hue. */
    final LinkedHashMap<String, String> devices = new LinkedHashMap<>();
    JSONObject customNames = new JSONObject();

    static final String[] TUNING_KEYS = {"t_range", "t_bass", "t_mid", "t_treble", "t_gate", "t_decay", "t_beat", "t_delay"};

    Settings(Prefs prefs) {
        this.prefs = prefs;
        loadTuning();
        loadDevices();
    }

    void loadTuning() {
        Prefs p = prefs;
        Tuning.rangeDb = p.getInt("t_range", 24);
        Tuning.bassDb = p.getInt("t_bass", 0);
        Tuning.midDb = p.getInt("t_mid", 0);
        Tuning.trebleDb = p.getInt("t_treble", 0);
        Tuning.gate = p.getInt("t_gate", 0);
        Tuning.decay = p.getInt("t_decay", 75) / 100.0;
        Tuning.beatRatio = p.getInt("t_beat", 130) / 100.0;
        Tuning.delayMs = p.getInt("t_delay", 0);
        Tuning.directMode = p.getBool("mode_direct", true);
        Tuning.directEffect = Math.max(0, Math.min(p.getInt("d_effect", 0), DirectEffects.NAMES.length - 1));
        Tuning.hue = p.getInt("d_hue", 0);
        Tuning.gradient = Math.max(0, Math.min(p.getInt("d_gradient", 0), DirectEffects.GRADIENT_NAMES.length - 1));
        Tuning.mirror = p.getBool("d_mirror", true);
        Tuning.additive = p.getBool("d_additive", true);
        Tuning.blur = p.getInt("d_blur", 2);
        Tuning.roll = p.getInt("d_roll", 0);
        Tuning.scrollSpeed = p.getInt("d_speed", 3);
        Tuning.brightness = p.getInt("app_bri", 80) / 100.0;
        Tuning.micMode = p.getBool("mic_mode", false);
        Tuning.batterySaver = false;   // no battery to save on a PC
        Tuning.autoCycleSec = p.getInt("auto_cycle", 0);
        Tuning.beatColors = p.getBool("beat_colors", false);
        Tuning.autoOffMin = p.getInt("auto_off", 0);
        Tuning.disabled.clear();
        Tuning.disabled.addAll(stringSet("dev_disabled"));
        Tuning.flipped.clear();
        Tuning.flipped.addAll(stringSet("dev_flip"));
        customNames = obj("dev_names");
        JSONObject hu = obj("hue_users");
        for (Iterator<String> it = hu.keys(); it.hasNext(); ) {
            String k = it.next();
            HueLink.users.put(k, hu.optString(k));
        }
        intMap("dev_leds", Tuning.ledCount, 1, 100000);
        intMap("dev_matrix", Tuning.matrixWidth, 1, 1000);
        intMap("dev_bri", Tuning.deviceBrightness, 5, 100);
        intMap("dev_effect", Tuning.deviceEffect, 0, DirectEffects.NAMES.length - 1);
    }

    void resetAudioTuning() {
        for (String k : TUNING_KEYS) prefs.remove(k);
        loadTuning();
    }

    private java.util.Set<String> stringSet(String key) {
        java.util.Set<String> out = new java.util.HashSet<>();
        JSONArray a = new JSONArray(prefs.getString(key, "[]").startsWith("[") ? prefs.getString(key, "[]") : "[]");
        for (int i = 0; i < a.length(); i++) out.add(a.optString(i));
        return out;
    }

    private JSONObject obj(String key) {
        try { return new JSONObject(prefs.getString(key, "{}")); } catch (Exception e) { return new JSONObject(); }
    }

    private void intMap(String key, Map<String, Integer> into, int min, int max) {
        into.clear();
        JSONObject o = obj(key);
        for (Iterator<String> it = o.keys(); it.hasNext(); ) {
            String k = it.next();
            int v = o.optInt(k, Integer.MIN_VALUE);
            if (v != Integer.MIN_VALUE) into.put(k, Math.max(min, Math.min(max, v)));
        }
    }

    void saveDeviceSettings() {
        prefs.put("dev_disabled", new JSONArray(Tuning.disabled).toString())
                .put("dev_flip", new JSONArray(Tuning.flipped).toString())
                .put("dev_effect", new JSONObject(new HashMap<String, Object>(Tuning.deviceEffect)).toString())
                .put("dev_bri", new JSONObject(new HashMap<String, Object>(Tuning.deviceBrightness)).toString())
                .put("dev_leds", new JSONObject(new HashMap<String, Object>(Tuning.ledCount)).toString())
                .put("dev_matrix", new JSONObject(new HashMap<String, Object>(Tuning.matrixWidth)).toString())
                .put("dev_names", customNames.toString());
    }

    void saveHueUsers() {
        prefs.put("hue_users", new JSONObject(new HashMap<String, Object>(HueLink.users)).toString());
    }

    void loadDevices() {
        devices.clear();
        JSONObject o = obj("devices");
        JSONArray order = o.optJSONArray("order");
        if (order != null) {
            for (int i = 0; i < order.length(); i++) {
                String ip = order.optString(i);
                devices.put(ip, o.optString(ip, ip + "|"));
            }
        }
    }

    void saveDevices() {
        JSONObject o = new JSONObject();
        JSONArray order = new JSONArray();
        for (Map.Entry<String, String> e : devices.entrySet()) {
            order.put(e.getKey());
            o.put(e.getKey(), e.getValue());
        }
        o.put("order", order);
        prefs.put("devices", o.toString());
    }

    String displayName(String key) {
        if (customNames.has(key)) return customNames.optString(key);
        String v = devices.get(key);
        String n = v != null ? v.split("\\|", -1)[0] : "";
        return n.isEmpty() || n.equals(key) ? ColorLight.hostOf(key) : n;
    }

    /** Short kind label: "Yeelight", "Govee", "Philips Hue", "300 LED" or "WLED". */
    String kind(String key) {
        if (key.startsWith("y:")) return "Yeelight";
        if (key.startsWith("g:")) return "Govee";
        if (key.startsWith("h:")) return "Philips Hue";
        String[] info = devices.getOrDefault(key, "|").split("\\|", -1);
        return info.length > 1 && !info[1].isEmpty() && !info[1].equals("0") ? info[1] + " LED" : "WLED";
    }

    // ---- favourites: effect + colours + shape, saved by name
    static final String[] SCENE_INT_KEYS = {"d_effect", "d_gradient", "d_hue", "d_blur", "d_roll", "d_speed"};

    JSONArray favourites() {
        try { return new JSONArray(prefs.getString("favourites", "[]")); } catch (Exception e) { return new JSONArray(); }
    }

    void saveFavourite(String name) {
        JSONObject f = new JSONObject();
        f.put("name", name);
        f.put("d_effect", Tuning.directEffect);
        f.put("d_gradient", Tuning.gradient);
        f.put("d_hue", Tuning.hue);
        f.put("d_blur", Tuning.blur);
        f.put("d_roll", Tuning.roll);
        f.put("d_speed", Tuning.scrollSpeed);
        f.put("d_mirror", Tuning.mirror);
        f.put("d_additive", Tuning.additive);
        JSONArray all = favourites();
        all.put(f);
        prefs.put("favourites", all.toString());
    }

    void deleteFavourite(int index) {
        JSONArray all = favourites();
        all.remove(index);
        prefs.put("favourites", all.toString());
    }

    void applyFavourite(JSONObject f) {
        for (String k : SCENE_INT_KEYS) if (f.has(k)) prefs.put(k, f.optInt(k));
        if (f.has("d_mirror")) prefs.put("d_mirror", f.optBoolean("d_mirror"));
        if (f.has("d_additive")) prefs.put("d_additive", f.optBoolean("d_additive"));
        prefs.put("mode_direct", true);
        loadTuning();
    }

}

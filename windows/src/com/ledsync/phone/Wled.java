// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 LedSync contributors
package com.ledsync.phone;

import org.json.JSONArray;
import org.json.JSONObject;

import java.io.ByteArrayOutputStream;
import java.io.InputStream;
import java.io.OutputStream;
import java.net.HttpURLConnection;
import java.net.URI;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;

/** WLED's JSON API (and plain HTTP helpers). */
final class Wled {
    private Wled() { }

    static String get(String url, int timeoutMs) throws Exception {
        HttpURLConnection c = (HttpURLConnection) URI.create(url).toURL().openConnection();
        c.setConnectTimeout(timeoutMs);
        c.setReadTimeout(timeoutMs + 2000);
        try (InputStream in = c.getInputStream()) {
            ByteArrayOutputStream out = new ByteArrayOutputStream();
            byte[] buf = new byte[8192];
            int n;
            while ((n = in.read(buf)) > 0) out.write(buf, 0, n);
            return out.toString(StandardCharsets.UTF_8);
        } finally {
            c.disconnect();
        }
    }

    /** Body of any answer, also of errors like 404 (some ESP firmwares are recognised by their error page). */
    static String getAnyStatus(String url, int timeoutMs) throws Exception {
        HttpURLConnection c = (HttpURLConnection) URI.create(url).toURL().openConnection();
        c.setConnectTimeout(timeoutMs);
        c.setReadTimeout(timeoutMs + 2000);
        try {
            InputStream in = c.getResponseCode() < 400 ? c.getInputStream() : c.getErrorStream();
            if (in == null) return "";
            try (in) { return new String(in.readAllBytes(), StandardCharsets.UTF_8); }
        } finally {
            c.disconnect();
        }
    }

    static void post(String url, String json) throws Exception {
        HttpURLConnection c = (HttpURLConnection) URI.create(url).toURL().openConnection();
        c.setConnectTimeout(3000);
        c.setReadTimeout(5000);
        c.setRequestMethod("POST");
        c.setDoOutput(true);
        c.setRequestProperty("Content-Type", "application/json");
        try (OutputStream o = c.getOutputStream()) {
            o.write(json.getBytes(StandardCharsets.UTF_8));
        }
        int code = c.getResponseCode();
        c.disconnect();
        if (code != 200) throw new IllegalStateException("HTTP " + code);
    }

    /** /json/info of a WLED, or null if it does not answer like one. */
    static JSONObject info(String host, int timeoutMs) {
        try {
            JSONObject o = new JSONObject(get("http://" + host + "/json/info", timeoutMs));
            return o.has("leds") ? o : null;
        } catch (Exception e) {
            return null;
        }
    }

    /** LED count from WLED's JSON API; 0 when it is not a WLED. */
    static int ledCount(String host) {
        JSONObject info = info(host, 3000);
        return info == null ? 0 : Math.max(0, info.getJSONObject("leds").optInt("count", 0));
    }

    /** WLED's own audio-reactive effects: {ids, labels, current effect id}. */
    static Object[] audioEffects(String host) throws Exception {
        JSONArray names = new JSONArray(get("http://" + host + "/json/eff", 3000));
        JSONArray data = new JSONArray(get("http://" + host + "/json/fxdata", 3000));
        JSONObject state = new JSONObject(get("http://" + host + "/json/state", 3000));
        JSONObject info = new JSONObject(get("http://" + host + "/json/info", 3000));
        JSONObject leds = info.optJSONObject("leds");
        boolean isMatrix = leds != null && leds.has("matrix");
        int currentFx = -1;
        JSONArray segs = state.optJSONArray("seg");
        if (segs != null && segs.length() > 0) currentFx = segs.getJSONObject(0).optInt("fx", -1);
        List<Integer> ids = new ArrayList<>();
        List<String> labels = new ArrayList<>();
        for (int i = 0; i < names.length() && i < data.length(); i++) {
            // fxdata entry: "sliders;colors;palette;flags;defaults", flags e.g. "1v", "01f", "2f"
            String[] parts = data.optString(i, "").split(";", -1);
            String flags = parts.length > 3 ? parts[3] : "";
            boolean only2D = flags.indexOf('2') >= 0 && flags.indexOf('1') < 0;
            if (only2D && !isMatrix) continue;
            String name = names.optString(i, "");
            if (name.startsWith("RSVD") || name.equals("-")) continue;
            if (flags.indexOf('v') >= 0 || flags.indexOf('f') >= 0) {
                ids.add(i);
                labels.add(name + (flags.indexOf('f') >= 0 ? "  ♫" : "  ♪"));
            }
        }
        return new Object[]{ids, labels, currentFx};
    }
}

// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 LedSync contributors
package com.ledsync.phone;

import java.io.BufferedReader;
import java.io.DataInputStream;
import java.io.File;
import java.io.IOException;
import java.io.InputStream;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;

/**
 * The PC's audio as 16-bit mono PCM at 48 kHz. It comes from ledsync-audio.exe (WASAPI loopback of the
 * default output, or the microphone), which runs next to LedSync and writes the samples to a pipe.
 * Outside Windows (development) a microphone is read with Java Sound instead.
 */
final class AudioInput implements AutoCloseable {
    static final int SAMPLE_RATE = 48000;

    private final Process helper;
    private final InputStream in;
    private final javax.sound.sampled.TargetDataLine line;
    private final byte[] raw = new byte[8192];
    /** Name of the device being listened to, or null. */
    volatile String device;
    /** Last problem reported by the helper, or null. */
    volatile String error;

    /** Development only (-Dledsync.demo=true): a made-up song (kick, bass line, hi-hat) instead of a device. */
    private final boolean demo = Boolean.getBoolean("ledsync.demo");
    private long demoPos, demoStartNs;

    AudioInput(boolean mic) throws Exception {
        File exe = helperExe();
        if (demo) {
            helper = null;
            in = null;
            line = null;
            device = "demo";
            demoStartNs = System.nanoTime();
        } else if (exe != null) {
            ProcessBuilder pb = new ProcessBuilder(exe.getPath());
            if (mic) pb.command().add("--mic");
            helper = pb.start();
            helper.getOutputStream().close();
            in = new DataInputStream(helper.getInputStream());
            line = null;
            Thread t = new Thread(this::readStatus, "audio-status");
            t.setDaemon(true);
            t.start();
        } else {
            javax.sound.sampled.AudioFormat f = new javax.sound.sampled.AudioFormat(SAMPLE_RATE, 16, 1, true, false);
            line = javax.sound.sampled.AudioSystem.getTargetDataLine(f);
            line.open(f, SAMPLE_RATE / 5 * 2);
            line.start();
            helper = null;
            in = null;
            device = line.getLineInfo().toString();
        }
    }

    /** ledsync-audio.exe next to LedSync.exe, or null when not on Windows. */
    private static File helperExe() {
        String home = System.getProperty("ledsync.home");
        if (home == null) return null;
        File f = new File(home, "ledsync-audio.exe");
        return f.isFile() ? f : null;
    }

    private void readStatus() {
        try (BufferedReader r = new BufferedReader(new InputStreamReader(helper.getErrorStream(), StandardCharsets.UTF_8))) {
            String s;
            while ((s = r.readLine()) != null) {
                if (s.startsWith("device ")) { device = s.substring(7); error = null; }
                else if (s.startsWith("error ")) error = s.substring(6);
            }
        } catch (IOException ignored) { }
    }

    /** Fills buf[off..off+len) with samples, blocking until they are there. Returns the count, or -1 at the end. */
    int read(short[] buf, int off, int len) throws IOException {
        if (demo) return demoRead(buf, off, len);
        int bytes = Math.min(len * 2, raw.length);
        int got = 0;
        while (got < bytes) {
            int n = in != null ? in.read(raw, got, bytes - got) : line.read(raw, got, bytes - got);
            if (n < 0) return got == 0 ? -1 : got / 2;
            got += n;
        }
        for (int i = 0; i < got / 2; i++) buf[off + i] = (short) ((raw[2 * i] & 255) | (raw[2 * i + 1] << 8));
        return got / 2;
    }

    private int demoRead(short[] buf, int off, int len) {
        // real time: wait until these samples would have been played
        long due = demoStartNs + (demoPos + len) * 1_000_000_000L / SAMPLE_RATE;
        long wait = due - System.nanoTime();
        if (wait > 0) {
            try { Thread.sleep(wait / 1_000_000, (int) (wait % 1_000_000)); } catch (InterruptedException ignored) { }
        }
        java.util.Random rnd = new java.util.Random(demoPos);
        for (int i = 0; i < len; i++) {
            double t = (demoPos + i) / (double) SAMPLE_RATE;
            double beat = t % 0.5;                       // 120 BPM
            double kick = Math.sin(2 * Math.PI * (50 + 80 * Math.exp(-beat * 30)) * beat) * Math.exp(-beat * 8);
            double bass = 0.3 * Math.sin(2 * Math.PI * (55 * (1 + ((int) (t / 2) % 4) / 4.0)) * t);
            double hat = (t % 0.25 > 0.125 && t % 0.25 < 0.15) ? (rnd.nextDouble() - 0.5) * 0.4 : 0;
            double lead = 0.15 * Math.sin(2 * Math.PI * 660 * (1 + ((int) (t * 4) % 3) / 6.0) * t);
            buf[off + i] = (short) Math.max(-32767, Math.min(32767, (kick * 0.8 + bass + hat + lead) * 12000));
        }
        demoPos += len;
        return len;
    }

    @Override
    public void close() {
        if (helper != null) {
            helper.destroy();
            try { in.close(); } catch (IOException ignored) { }
        }
        if (line != null) { line.stop(); line.close(); }
    }
}

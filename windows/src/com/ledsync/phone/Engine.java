// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 LedSync contributors
package com.ledsync.phone;

import java.net.DatagramPacket;
import java.net.DatagramSocket;
import java.net.InetAddress;
import java.net.MulticastSocket;
import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.Locale;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.Future;

/**
 * The sync loop of the Windows version (the Android one lives in CaptureService): reads the PC's audio,
 * analyses it 50 times a second and sends the effects to every light. Same behaviour and packets as on
 * the phone: DNRGB realtime on UDP 21324, WLED Sound Sync on UDP 11988, one colour to Yeelight/Govee/Hue.
 */
final class Engine {
    static final int SYNC_PORT = 11988;
    static final int REALTIME_PORT = 21324;
    private static final int DNRGB_MAX_LEDS = 489;
    private static final int HOP = AudioInput.SAMPLE_RATE / 50; // 20 ms -> 50 packets/s

    static volatile boolean running = false;
    static volatile String status = "";
    static volatile AudioAnalyzer analyzer;
    /** Name of the Windows device being listened to. */
    static volatile String audioDevice;
    /** Called (on the sync thread) whenever the effect changes by itself, e.g. the automatic change. */
    static volatile Runnable onEffectChanged;
    /** Called when the loop ends by itself (error, silence). */
    static volatile Runnable onStopped;

    private static Thread worker;
    private static volatile boolean stop;
    private static int generation;

    private Engine() { }

    static synchronized void start(List<String> targets, boolean multicast) {
        if (running) return;
        stop = false;
        running = true;
        status = L.t("Avvio…", "Starting…");
        int gen = ++generation;
        worker = new Thread(() -> runLoop(targets, multicast, gen), "ledsync-sync");
        worker.setPriority(Thread.MAX_PRIORITY);
        worker.start();
    }

    static synchronized void stop() {
        stop = true;
        running = false;
        Thread w = worker;
        if (w != null) {
            try { w.join(3000); } catch (InterruptedException ignored) { }
        }
    }

    /** Next effect of the "party" list (tray menu and automatic change). */
    static void nextEffect(Prefs prefs) {
        int[] list = DirectEffects.PARTY;
        int at = -1;
        for (int i = 0; i < list.length; i++) if (list[i] == Tuning.directEffect) at = i;
        Tuning.directEffect = list[(at + 1) % list.length];
        prefs.put("d_effect", Tuning.directEffect);
        Runnable r = onEffectChanged;
        if (r != null) r.run();
    }

    static Prefs prefs;

    private static boolean stopped(int gen) {
        return stop || gen != generation;
    }

    private static void runLoop(List<String> targets, boolean multicast, int gen) {
        AudioInput rec = null;
        List<ColorDevice> lamps = new ArrayList<>();
        DatagramSocket socket = null;
        long silentSinceMs = 0, nextCycleMs = 0;
        boolean stoppedBySilence = false;
        try {
            rec = new AudioInput(Tuning.micMode);
            List<Device> devices = new ArrayList<>();
            // LED counts are read in parallel, so a light that is off delays the start by 3 s at most
            ExecutorService pool = Executors.newCachedThreadPool();
            List<String> keys = new ArrayList<>();
            List<Future<Device>> pending = new ArrayList<>();
            for (String t : targets) {
                if (ColorLight.isColorKey(t)) {
                    lamps.add(new ColorDevice(t, ColorLight.forKey(t)));
                    continue;
                }
                keys.add(t);
                pending.add(pool.submit(() -> {
                    InetAddress addr = InetAddress.getByName(t);
                    Integer manual = Tuning.ledCount.get(t);
                    int fetched = Wled.ledCount(t);   // 0 = no WLED JSON API (e.g. word clock, ESPHome)
                    Device dv = new Device(t, addr, manual != null ? manual : fetched > 0 ? fetched : 300);
                    dv.isWled = fetched > 0;
                    return dv;
                }));
            }
            for (int i = 0; i < pending.size(); i++) {
                try {
                    devices.add(pending.get(i).get());
                } catch (Exception e) {
                    status = L.t("Indirizzo non valido: ", "Invalid address: ") + keys.get(i);
                }
            }
            pool.shutdown();
            InetAddress multicastAddr = (devices.isEmpty() && multicast) ? InetAddress.getByName("239.0.0.1") : null;
            if (devices.isEmpty() && lamps.isEmpty() && multicastAddr == null) {
                throw new IllegalStateException(L.t("Nessun dispositivo impostato", "No device set up"));
            }
            MulticastSocket ms = new MulticastSocket();
            ms.setTimeToLive(2);
            socket = ms;

            for (ColorDevice y : lamps) if (!Tuning.disabled.contains(y.key)) y.link.openAsync();

            AudioAnalyzer an = new AudioAnalyzer(AudioInput.SAMPLE_RATE);
            analyzer = an;
            short[] buf = new short[HOP];
            byte[] packet = new byte[AudioAnalyzer.PACKET_SIZE];
            int errors = 0;
            long lastErrorMs = 0;
            ArrayDeque<Object[]> queue = new ArrayDeque<>();
            long frameNo = 0;
            while (!stopped(gen)) {
                frameNo++;
                int filled = 0;
                while (filled < HOP && !stopped(gen)) {
                    int r = rec.read(buf, filled, HOP - filled);
                    if (r < 0) throw new IllegalStateException(rec.error != null ? rec.error
                            : L.t("La cattura dell'audio si è chiusa", "Audio capture closed"));
                    filled += r;
                }
                audioDevice = rec.device;
                an.process(buf, filled, packet);
                // automatic stop after a long silence
                if (an.lastSilent) {
                    if (silentSinceMs == 0) silentSinceMs = System.currentTimeMillis();
                    else if (Tuning.autoOffMin > 0 && System.currentTimeMillis() - silentSinceMs > Tuning.autoOffMin * 60_000L) {
                        stoppedBySilence = true;
                        break;
                    }
                } else silentSinceMs = 0;
                // automatic effect change: when the time is up, wait for a beat so the change lands on the music
                if (Tuning.autoCycleSec > 0 && Tuning.directMode) {
                    long nowMs = System.currentTimeMillis();
                    if (nextCycleMs == 0) nextCycleMs = nowMs + Tuning.autoCycleSec * 1000L;
                    if (nowMs >= nextCycleMs && (an.lastPeak || nowMs >= nextCycleMs + 4000)) {
                        nextEffect(prefs);
                        nextCycleMs = nowMs + Tuning.autoCycleSec * 1000L;
                    }
                } else nextCycleMs = 0;
                // frame items: {address, port, packet} for UDP, {ColorLight, int[] rgb or null=off}
                List<Object[]> frame = new ArrayList<>();
                int active = 0;
                for (Device dv : devices) {
                    if (Tuning.disabled.contains(dv.key)) continue;
                    if (!Tuning.directMode && dv.isWled) continue;   // handled by sound sync below
                    active++;
                    dv.fx.update(an);
                    Integer gridW = Tuning.matrixWidth.get(dv.key);
                    if (gridW != null && gridW > 0 && gridW <= dv.leds)
                        dv.fx.renderMatrix(Tuning.effectFor(dv.key), dv.leds, gridW, Tuning.hue, dv.pixels);
                    else dv.fx.render(Tuning.effectFor(dv.key), dv.leds, Tuning.hue, dv.pixels);
                    finishFrame(dv.pixels, dv.leds, Tuning.flipped.contains(dv.key), dv.key);
                    // skip frames that repeat the last one, but refresh every 500 ms so WLED stays in realtime mode
                    long nowNs = System.nanoTime();
                    boolean same = dv.lastSent != null && Arrays.equals(dv.lastSent, dv.pixels);
                    if (same && nowNs - dv.lastSentNs < 500_000_000L) continue;
                    if (dv.lastSent == null) dv.lastSent = new byte[dv.pixels.length];
                    System.arraycopy(dv.pixels, 0, dv.lastSent, 0, dv.pixels.length);
                    dv.lastSentNs = nowNs;
                    for (byte[] pk : dnrgbPackets(dv.pixels, dv.leds)) frame.add(new Object[]{dv.addr, REALTIME_PORT, pk});
                }
                if (!Tuning.directMode) {
                    byte[] pk = packet.clone();
                    for (Device dv : devices) {
                        if (Tuning.disabled.contains(dv.key) || !dv.isWled) continue;
                        active++;
                        frame.add(new Object[]{dv.addr, SYNC_PORT, pk});
                    }
                    if (multicastAddr != null) { frame.add(new Object[]{multicastAddr, SYNC_PORT, pk}); active++; }
                }
                String lampNote = null;
                for (ColorDevice y : lamps) {
                    if (Tuning.disabled.contains(y.key)) {
                        if (y.link.isOpen()) frame.add(new Object[]{y.link, null});
                        continue;
                    }
                    if (!y.link.isOpen()) {
                        y.link.openAsync();
                        lampNote = y.link.error() != null ? y.link.error() : L.t("Collegamento a ", "Connecting to ") + ColorLight.hostOf(y.key) + "…";
                        continue;
                    }
                    if (y.link.error() != null) lampNote = y.link.error();
                    else if (y.link.note() != null) lampNote = y.link.note();
                    active++;
                    y.fx.update(an);
                    y.fx.render(Tuning.effectFor(y.key), ColorDevice.PIXELS, Tuning.hue, y.pixels);
                    finishFrame(y.pixels, ColorDevice.PIXELS, false, y.key);
                    frame.add(new Object[]{y.link, averageColor(y.pixels, ColorDevice.PIXELS)});
                }
                if (frameNo % 10 == 0) {
                    String info = active == 0 ? L.t("Tutti i dispositivi sono spenti", "All devices are off")
                            : (Tuning.directMode ? L.t("Effetto attivo su ", "Effect running on ") : L.t("Sound sync verso ", "Sound sync to ")) + active
                            + (active == 1 ? L.t(" dispositivo", " device") : L.t(" dispositivi", " devices"));
                    if (an.beats.confident()) info += String.format(Locale.ROOT, " · %.0f BPM", an.beats.bpm);
                    if (rec.error != null) info += "\n" + L.t("Audio: ", "Audio: ") + rec.error;
                    if (lampNote != null) info += "\n" + lampNote;
                    if (System.currentTimeMillis() - lastErrorMs > 3000) status = info;
                }
                // optional delay to line up with Bluetooth speakers: hold frames back, send when due
                long now = System.nanoTime();
                queue.addLast(new Object[]{now, frame});
                long delayNs = Math.max(0, Tuning.delayMs) * 1_000_000L;
                while (!queue.isEmpty() && now - (long) queue.peekFirst()[0] >= delayNs) {
                    @SuppressWarnings("unchecked") List<Object[]> due = (List<Object[]>) queue.pollFirst()[1];
                    for (Object[] item : due) {
                        if (item[0] instanceof ColorLight) {
                            ColorLight link = (ColorLight) item[0];
                            int[] c = (int[]) item[1];
                            if (c == null) link.setOff(true);
                            else {
                                link.setOff(false);
                                link.show(c[0], c[1], c[2]);
                            }
                            continue;
                        }
                        byte[] pk = (byte[]) item[2];
                        try {
                            socket.send(new DatagramPacket(pk, pk.length, (InetAddress) item[0], (int) item[1]));
                        } catch (Exception e) {
                            if (++errors % 250 == 1) {
                                status = L.t("Errore di rete: ", "Network error: ") + e.getMessage();
                                lastErrorMs = System.currentTimeMillis();
                            }
                        }
                    }
                }
            }
            status = stoppedBySilence
                    ? L.t("Fermato dopo ", "Stopped after ") + Tuning.autoOffMin + L.t(" minuti di silenzio", " minutes of silence")
                    : L.t("Fermato", "Stopped");
        } catch (Exception e) {
            status = L.t("Errore: ", "Error: ") + e.getMessage();
            e.printStackTrace();
        } finally {
            if (rec != null) rec.close();
            if (socket != null) socket.close();
            for (ColorDevice y : lamps) y.link.dispose();
            analyzer = null;
            audioDevice = null;
            boolean byItself = gen == generation && !stop;
            synchronized (Engine.class) {
                if (gen == generation) running = false;
            }
            Runnable r = onStopped;
            if (byItself && r != null) r.run();
        }
    }

    /** A one-colour light (Yeelight, Govee, Hue): the effect is rendered on a few virtual pixels and averaged. */
    private static final class ColorDevice {
        static final int PIXELS = 30;
        final String key;
        final ColorLight link;
        final DirectEffects fx = new DirectEffects();
        final byte[] pixels = new byte[PIXELS * 3];

        ColorDevice(String key, ColorLight link) {
            this.key = key;
            this.link = link;
        }
    }

    /** One WLED: its own LED count, renderer and pixel buffer. */
    private static final class Device {
        final String key;
        final InetAddress addr;
        final int leds;
        final DirectEffects fx = new DirectEffects();
        final byte[] pixels;
        boolean isWled = true;
        byte[] lastSent;
        long lastSentNs;

        Device(String key, InetAddress addr, int leds) {
            this.key = key;
            this.addr = addr;
            this.leds = leds;
            this.pixels = new byte[leds * 3];
        }
    }

    /** Applies the app brightness, the device's own brightness and its direction to a rendered frame. */
    static void finishFrame(byte[] px, int leds, boolean flip, String key) {
        Integer own = key == null ? null : Tuning.deviceBrightness.get(key);
        double bri = Math.max(0, Math.min(1, Tuning.brightness * (own == null ? 1 : own / 100.0)));
        if (bri < 0.999) {
            for (int i = 0; i < leds * 3; i++) px[i] = (byte) Math.round((px[i] & 255) * bri);
        }
        if (flip) {
            for (int i = 0, j = leds - 1; i < j; i++, j--) {
                for (int c = 0; c < 3; c++) {
                    byte t = px[i * 3 + c];
                    px[i * 3 + c] = px[j * 3 + c];
                    px[j * 3 + c] = t;
                }
            }
        }
    }

    /** Average colour of a frame, boosted a little because effects rarely light every pixel. */
    static int[] averageColor(byte[] px, int leds) {
        long r = 0, g = 0, b = 0;
        for (int i = 0; i < leds; i++) {
            r += px[i * 3] & 255;
            g += px[i * 3 + 1] & 255;
            b += px[i * 3 + 2] & 255;
        }
        return new int[]{(int) Math.min(255, r * 1.6 / leds), (int) Math.min(255, g * 1.6 / leds), (int) Math.min(255, b * 1.6 / leds)};
    }

    /** WLED UDP realtime "DNRGB" (protocol 4): [4, timeout s, start hi, start lo, R,G,B...], 489 LEDs per packet. */
    static List<byte[]> dnrgbPackets(byte[] rgb, int ledCount) {
        List<byte[]> out = new ArrayList<>();
        for (int start = 0; start < ledCount; start += DNRGB_MAX_LEDS) {
            int n = Math.min(DNRGB_MAX_LEDS, ledCount - start);
            byte[] p = new byte[4 + n * 3];
            p[0] = 4;
            p[1] = 2;
            p[2] = (byte) (start >> 8);
            p[3] = (byte) start;
            System.arraycopy(rgb, start * 3, p, 4, n * 3);
            out.add(p);
        }
        return out;
    }
}

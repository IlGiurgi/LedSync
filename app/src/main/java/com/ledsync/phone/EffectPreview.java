// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 LedSync contributors
package com.ledsync.phone;

import android.content.Context;
import android.graphics.Canvas;
import android.graphics.Paint;
import android.graphics.RectF;
import android.os.Handler;
import android.os.Looper;
import android.view.View;

import java.util.ArrayList;
import java.util.List;

/**
 * Small animated previews of the effects. They follow the music the app is listening to while it is
 * running; while it is stopped they play, dimmed, along to a small built-in beat so the screen is alive
 * and each effect shows what it does.
 */
final class EffectPreview {
    private final List<Strip> strips = new ArrayList<>();
    private final Handler ui = new Handler(Looper.getMainLooper());
    private boolean running;
    private Demo demo;

    private final Runnable tick = new Runnable() {
        @Override public void run() {
            if (!running) return;
            AudioAnalyzer a = CaptureService.running ? CaptureService.analyzer : null;
            float dim = 1f;
            if (a == null) {
                if (demo == null) demo = new Demo();
                a = demo.next();
                dim = 0.55f;
            }
            // one step per analysis frame (20 ms), like the effects on the lights
            for (Strip s : strips) { s.dim = dim; s.step(a); s.invalidate(); }
            ui.postDelayed(this, 20);
        }
    };

    /** A short synthetic groove (kick, bass, chords, hi-hats at 120 BPM) for the previews while stopped. */
    static final class Demo {
        private static final int SR = 48000, HOP = 960;
        private final AudioAnalyzer an = new AudioAnalyzer(SR);
        private final short[] buf = new short[HOP];
        private final byte[] out = new byte[AudioAnalyzer.PACKET_SIZE];
        private final java.util.Random rnd = new java.util.Random(3);
        private long t;

        AudioAnalyzer next() {
            for (int i = 0; i < HOP; i++, t++) {
                double s = (double) t / SR, beat = s % 0.5, six = s % 0.125, bar = s % 8;
                // 8-second loop: 4 s calmer, then 4 s with everything in
                boolean full = bar >= 4;
                double kick = beat < 0.15 ? 0.6 * Math.exp(-beat * 25) * Math.sin(2 * Math.PI * (50 + 80 * Math.exp(-beat * 40)) * beat) : 0;
                double bass = 0.2 * Math.sin(2 * Math.PI * new double[]{55, 55, 73.4, 65.4}[(int) (s / 2) % 4] * s);
                double env = Math.exp(-(s % 1.0) * 3) * (full ? 0.08 : 0.05);
                double chord = env * (Math.sin(2 * Math.PI * 262 * s) + Math.sin(2 * Math.PI * 330 * s) + Math.sin(2 * Math.PI * 392 * s)
                        + 0.5 * Math.sin(2 * Math.PI * 784 * s));
                double hat = full && six < 0.04 ? 0.12 * (rnd.nextDouble() - 0.5) * Math.exp(-six * 80) : 0;
                double v = (full ? kick : kick * 0.6) + bass + chord + hat;
                buf[i] = (short) Math.max(-32768, Math.min(32767, v * 32767 * 0.7));
            }
            an.process(buf, HOP, out);
            return an;
        }
    }

    Strip strip(Context c, int effect) {
        return strip(c, effect, 30, false);
    }

    /** A bigger strip with more LEDs and a soft glow under each light (the stage on the home page). */
    Strip strip(Context c, int effect, int leds, boolean glow) {
        Strip s = new Strip(c, effect, leds, glow);
        strips.add(s);
        return s;
    }

    void remove(List<? extends View> views) {
        strips.removeAll(views);
    }

    void start() {
        if (running) return;
        running = true;
        ui.post(tick);
    }

    void stop() {
        running = false;
        ui.removeCallbacks(tick);
    }

    /** A row of LEDs showing one effect. */
    static final class Strip extends View {
        private final int LEDS;
        private final boolean glow;
        private static final int[] GAMMA = new int[256];
        static {
            for (int i = 0; i < 256; i++) GAMMA[i] = (int) Math.round(255 * Math.pow(i / 255.0, 0.55));
        }
        private final DirectEffects fx = new DirectEffects();
        private final byte[] px;
        private final Paint paint = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final RectF rect = new RectF();
        int effect;
        float dim = 1f;

        Strip(Context c, int effect, int leds, boolean glow) {
            super(c);
            this.effect = effect;
            this.LEDS = leds;
            this.glow = glow;
            px = new byte[leds * 3];
            if (glow) {
                halo.setMaskFilter(new android.graphics.BlurMaskFilter(c.getResources().getDisplayMetrics().density * 9,
                        android.graphics.BlurMaskFilter.Blur.NORMAL));
            }
        }

        private final Paint halo = new Paint(Paint.ANTI_ALIAS_FLAG);

        void clear() {
            java.util.Arrays.fill(px, (byte) 0);
        }

        void step(AudioAnalyzer a) {
            fx.update(a);
            fx.render(effect, LEDS, Tuning.hue, px);
        }

        @Override
        protected void onDraw(Canvas c) {
            float w = getWidth(), h = glow ? getHeight() * 0.24f : getHeight();
            float top = glow ? getHeight() * 0.22f : 0;
            float gap = Math.max(1, w * (glow ? 0.004f : 0.006f));
            float lw = (w - gap * (LEDS - 1)) / LEDS;
            float r = Math.min(lw, h) / 2;
            for (int i = 0; i < LEDS; i++) {
                // brightened for the screen: real LEDs look much brighter than the same value on a phone
                int red = (int) (GAMMA[px[i * 3] & 255] * dim), g = (int) (GAMMA[px[i * 3 + 1] & 255] * dim), b = (int) (GAMMA[px[i * 3 + 2] & 255] * dim);
                float x = i * (lw + gap);
                rect.set(x, top, x + lw, top + h);
                paint.setColor(0x14FFFFFF);
                c.drawRoundRect(rect, r, r, paint);
                if (red + g + b > 6) {
                    int col = 0xFF000000 | (red << 16) | (g << 8) | b;
                    if (glow) {
                        // light spilling around the LED, like on a wall
                        halo.setColor((col & 0xFFFFFF) | 0x55000000);
                        c.drawRect(x, top + h * 0.2f, x + lw, top + h * 1.6f, halo);
                    }
                    paint.setColor(col);
                    c.drawRoundRect(rect, r, r, paint);
                }
            }
        }
    }
}

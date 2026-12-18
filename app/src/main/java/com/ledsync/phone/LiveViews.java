// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 LedSync contributors
package com.ledsync.phone;

import android.content.Context;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.LinearGradient;
import android.graphics.Matrix;
import android.graphics.Paint;
import android.graphics.Path;
import android.graphics.RadialGradient;
import android.graphics.RectF;
import android.graphics.Shader;
import android.graphics.SweepGradient;
import android.graphics.Typeface;
import android.os.SystemClock;
import android.view.View;
import android.widget.TextView;

/**
 * The animated parts of the main screen. They all take their colours from the chosen effect and
 * gradient, and move with the music the app is listening to (slow and calm while it is stopped).
 */
final class LiveViews {
    private LiveViews() { }

    // ------------------------------------------------------------------ shared signal

    /** Bass level 0..1 of what the app hears right now (0 while stopped). */
    static float bass() {
        AudioAnalyzer a = CaptureService.running ? CaptureService.analyzer : null;
        if (a == null) return 0f;
        int[] b = a.lastBands;
        return Math.min(1f, (b[0] + b[1] + b[2]) / (3f * 255f));
    }

    static boolean listening() {
        return CaptureService.running && CaptureService.analyzer != null;
    }

    /** Colour of the playing effect at position t (0..1), opaque. */
    static int palette(double t) {
        return 0xFF000000 | DirectEffects.previewColor(Tuning.directEffect, t);
    }

    static int lerpColor(int a, int b, float t) {
        int ar = (a >> 16) & 255, ag = (a >> 8) & 255, ab = a & 255, aa = a >>> 24;
        int br = (b >> 16) & 255, bg = (b >> 8) & 255, bb = b & 255, ba = b >>> 24;
        return ((int) (aa + (ba - aa) * t) << 24) | ((int) (ar + (br - ar) * t) << 16)
                | ((int) (ag + (bg - ag) * t) << 8) | (int) (ab + (bb - ab) * t);
    }

    static int withAlpha(int c, float a) {
        return (Math.max(0, Math.min(255, Math.round(a * 255))) << 24) | (c & 0xFFFFFF);
    }

    /** Frames are spaced wider in battery-saver mode. */
    static void nextFrame(View v) {
        if (Tuning.batterySaver) v.postInvalidateDelayed(33);
        else v.postInvalidateOnAnimation();
    }

    /** Seconds since the previous frame, capped so a pause does not make things jump. */
    private static float step(long[] last) {
        long now = SystemClock.uptimeMillis();
        float dt = last[0] == 0 ? 0.016f : Math.min(0.1f, (now - last[0]) / 1000f);
        last[0] = now;
        return dt;
    }

    // ------------------------------------------------------------------ background

    /**
     * Soft coloured lights drifting behind the whole screen, like the glow of LEDs on a wall.
     * They follow the chosen colours, breathe slowly and swell with the bass.
     */
    static final class Aurora extends View {
        private final Paint paint = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final int[] col = new int[3];
        private final long[] last = {0};
        private float t, level, scrollShift;
        private boolean colorsSet;

        Aurora(Context c) {
            super(c);
        }

        void setScroll(int y) {
            scrollShift = -y * 0.12f;
            invalidate();
        }

        @Override
        protected void onDraw(Canvas c) {
            float dt = step(last);
            t += dt;
            float target = bass();
            level += (target - level) * (target > level ? 0.35f : 0.06f);
            int[] want = {palette(0.0), palette(0.5), palette(1.0)};
            for (int i = 0; i < 3; i++) col[i] = colorsSet ? lerpColor(col[i], want[i], Math.min(1f, dt * 2.5f)) : want[i];
            colorsSet = true;

            float w = getWidth(), h = getHeight();
            c.drawColor(MainActivity.BG);
            float base = listening() ? 0.26f : 0.22f;
            for (int i = 0; i < 3; i++) {
                double sp = 0.07 + i * 0.025;
                float cx = (float) (w * (0.5 + 0.42 * Math.sin(t * sp * 2 * Math.PI + i * 2.1)));
                float cy = (float) (h * (0.18 + 0.32 * i + 0.10 * Math.cos(t * sp * 1.6 * Math.PI + i))) + scrollShift * (0.6f + 0.4f * i);
                float r = w * (0.78f + 0.12f * (float) Math.sin(t * 0.5 + i) + 0.25f * level);
                float a = base + 0.06f * (float) Math.sin(t * 0.8 + i * 1.7) + 0.30f * level;
                int cc = i == 2 ? lerpColor(col[2], MainActivity.ACCENT, 0.35f) : col[i];
                paint.setShader(new RadialGradient(cx, cy, Math.max(1, r),
                        new int[]{withAlpha(cc, a), withAlpha(cc, a * 0.35f), 0}, new float[]{0f, 0.45f, 1f}, Shader.TileMode.CLAMP));
                c.drawRect(0, 0, w, h, paint);
            }
            paint.setShader(null);
            // keep the text readable: darker towards the bottom
            paint.setShader(new LinearGradient(0, 0, 0, h, 0x00000000, 0x66000000, Shader.TileMode.CLAMP));
            c.drawRect(0, 0, w, h, paint);
            paint.setShader(null);
            if (Tuning.batterySaver) postInvalidateDelayed(50);
            else postInvalidateDelayed(33); // 30 fps is plenty for a slow glow
        }
    }

    // ------------------------------------------------------------------ title

    /** The app name with a slow colour sweep through the chosen colours. */
    static final class GlowTitle extends TextView {
        private final Matrix m = new Matrix();
        private final long[] last = {0};
        private float phase;
        private int shaderFor;
        private LinearGradient shader;

        GlowTitle(Context c) {
            super(c);
        }

        @Override
        protected void onDraw(Canvas c) {
            float dt = step(last);
            phase += dt * (listening() ? 0.55f : 0.18f);
            float w = Math.max(1, getPaint().measureText(getText().toString()));
            int key = Tuning.directEffect * 1000 + Tuning.gradient * 7 + Tuning.hue;
            if (shader == null || key != shaderFor) {
                shaderFor = key;
                // softened towards white so the name stays easy to read whatever the colours
                int a = lerpColor(palette(0), 0xFFFFFFFF, 0.3f), b = lerpColor(palette(0.5), 0xFFFFFFFF, 0.3f), d = lerpColor(palette(1), 0xFFFFFFFF, 0.3f);
                int white = 0xFFFFFFFF;
                shader = new LinearGradient(0, 0, w * 2, 0, new int[]{white, a, b, d, white},
                        new float[]{0f, 0.25f, 0.5f, 0.75f, 1f}, Shader.TileMode.MIRROR);
            }
            m.setTranslate(-(phase % 2f) * w * 2, 0);
            shader.setLocalMatrix(m);
            getPaint().setShader(shader);
            super.onDraw(c);
            nextFrame(this);
        }
    }

    // ------------------------------------------------------------------ start / stop button

    /**
     * Round start/stop button: a turning ring in the effect colours, a glow that pumps with the bass,
     * rings that spread out on every beat, and a play icon that turns into a stop square.
     */
    static final class PowerOrb extends View {
        private final Paint paint = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final Paint stroke = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final Paint label = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final Matrix m = new Matrix();
        private final Path icon = new Path();
        private final RectF rect = new RectF();
        private final long[] last = {0};
        private final float[] rings = {-1, -1, -1, -1};
        private boolean on;
        private float onT, level, rot, t, sinceBeat = 1;
        private boolean lastPeak;
        String startText = "AVVIA", stopText = "FERMA";

        PowerOrb(Context c) {
            super(c);
            stroke.setStyle(Paint.Style.STROKE);
            label.setColor(Color.WHITE);
            label.setTextAlign(Paint.Align.CENTER);
            label.setTypeface(Typeface.create("sans-serif-medium", Typeface.NORMAL));
            label.setLetterSpacing(0.18f);
        }

        void setOn(boolean on) {
            if (this.on == on) return;
            this.on = on;
            setContentDescription(on ? stopText : startText);
            invalidate();
        }

        private float dp(float v) {
            return v * getResources().getDisplayMetrics().density;
        }

        @Override
        protected void onDraw(Canvas c) {
            float dt = step(last);
            t += dt;
            onT = Math.max(0, Math.min(1, onT + (on ? dt : -dt) / 0.45f));
            float e = onT * onT * (3 - 2 * onT); // smoothstep
            float target = bass();
            level += (target - level) * (target > level ? 0.55f : 0.12f);
            rot += dt * (18 + 60 * e + 220 * level);

            // a new ring on each beat
            AudioAnalyzer a = listening() ? CaptureService.analyzer : null;
            boolean peak = a != null && a.lastPeak;
            sinceBeat += dt;
            if (peak && !lastPeak && sinceBeat > 0.22f) {
                sinceBeat = 0;
                for (int i = 0; i < rings.length; i++) if (rings[i] < 0) { rings[i] = 0; break; }
            }
            lastPeak = peak;
            for (int i = 0; i < rings.length; i++) if (rings[i] >= 0) { rings[i] += dt / 0.9f; if (rings[i] >= 1) rings[i] = -1; }

            float w = getWidth(), h = getHeight(), cx = w / 2, cy = h / 2;
            float R = Math.min(w, h) * 0.30f;
            int c0 = palette(0), c1 = palette(0.5), c2 = palette(1);
            float breathe = 0.5f + 0.5f * (float) Math.sin(t * 1.6);

            // glow
            float gr = R * (1.9f + 0.45f * level);
            float ga = 0.10f + 0.08f * breathe * (1 - e) + e * (0.22f + 0.45f * level);
            paint.setShader(new RadialGradient(cx, cy, gr, new int[]{withAlpha(c1, ga), withAlpha(c0, ga * 0.4f), 0},
                    new float[]{0.35f, 0.7f, 1f}, Shader.TileMode.CLAMP));
            c.drawCircle(cx, cy, gr, paint);
            paint.setShader(null);

            // beat rings
            stroke.setStrokeWidth(dp(2));
            for (float r : rings) {
                if (r < 0) continue;
                float k = 1 - (1 - r) * (1 - r);
                stroke.setColor(withAlpha(lerpColor(c0, c2, r), (1 - r) * 0.8f));
                c.drawCircle(cx, cy, R * (1.08f + 0.75f * k), stroke);
            }

            // turning ring
            float ringR = R + dp(9);
            SweepGradient sweep = new SweepGradient(cx, cy, new int[]{c0, c1, c2, withAlpha(c2, 0.1f), c0}, null);
            m.setRotate(rot, cx, cy);
            sweep.setLocalMatrix(m);
            stroke.setShader(sweep);
            stroke.setStrokeWidth(dp(3.5f) + dp(2.5f) * level);
            stroke.setStrokeCap(Paint.Cap.ROUND);
            stroke.setAlpha((int) (255 * (0.55f + 0.45f * Math.max(e, breathe * 0.6f))));
            c.drawCircle(cx, cy, ringR, stroke);
            stroke.setShader(null);
            stroke.setAlpha(255);

            // disc: dark when off, effect colours when on, a little bigger on each kick
            float s = 1 + 0.06f * level * e;
            float dr = R * s;
            paint.setColor(MainActivity.CARD_2);
            c.drawCircle(cx, cy, dr, paint);
            if (e > 0) {
                paint.setShader(new LinearGradient(cx - dr, cy - dr, cx + dr, cy + dr,
                        lerpColor(MainActivity.ACCENT, c0, 0.45f), lerpColor(MainActivity.ACCENT_2, c2, 0.45f), Shader.TileMode.CLAMP));
                paint.setAlpha((int) (255 * e));
                c.drawCircle(cx, cy, dr, paint);
                paint.setShader(null);
                paint.setAlpha(255);
            }
            // a soft highlight on top, like glass
            paint.setShader(new LinearGradient(0, cy - dr, 0, cy + dr, 0x22FFFFFF, 0x00FFFFFF, Shader.TileMode.CLAMP));
            c.drawCircle(cx, cy, dr, paint);
            paint.setShader(null);
            stroke.setStrokeWidth(dp(1));
            stroke.setColor(0x26FFFFFF);
            c.drawCircle(cx, cy, dr, stroke);

            // icon: play triangle turning into a stop square
            float is = R * 0.34f;
            float iy = cy - R * 0.12f;
            paint.setColor(Color.WHITE);
            if (e < 1) {
                paint.setAlpha((int) (255 * (1 - e)));
                c.save();
                c.rotate(90 * e, cx, iy);
                c.scale(1 - 0.4f * e, 1 - 0.4f * e, cx, iy);
                icon.reset();
                icon.moveTo(cx - is * 0.75f, iy - is);
                icon.lineTo(cx + is * 1.0f, iy);
                icon.lineTo(cx - is * 0.75f, iy + is);
                icon.close();
                c.drawPath(icon, paint);
                c.restore();
            }
            if (e > 0) {
                paint.setAlpha((int) (255 * e));
                float q = is * (0.6f + 0.25f * e);
                rect.set(cx - q, iy - q, cx + q, iy + q);
                c.drawRoundRect(rect, q * 0.3f, q * 0.3f, paint);
            }
            paint.setAlpha(255);
            label.setTextSize(R * 0.17f);
            label.setAlpha((int) (255 * (0.75f + 0.25f * e)));
            c.drawText(e > 0.5f ? stopText : startText, cx, cy + R * 0.55f, label);
            nextFrame(this);
        }
    }

    // ------------------------------------------------------------------ visualiser

    /** 16-band visualiser: smooth bars in the effect colours, falling peak dots and a soft reflection. */
    static final class Bars extends View {
        private final Paint paint = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final RectF rect = new RectF();
        private final float[] smooth = new float[16], peak = new float[16], hold = new float[16];
        private final long[] last = {0};
        private float t;
        private AudioAnalyzer source;

        Bars(Context c) {
            super(c);
        }

        void update(AudioAnalyzer a) {
            source = a;
        }

        @Override
        protected void onDraw(Canvas c) {
            float dt = step(last);
            t += dt;
            float w = getWidth(), h = getHeight();
            float floor = h * 0.80f;               // bars stand on this line, the reflection is below
            float gap = w * 0.014f;
            float bw = (w - gap * 15) / 16f;
            float r = bw / 2;
            AudioAnalyzer a = source;
            for (int i = 0; i < 16; i++) {
                float v;
                if (a != null) v = a.lastBands[i] / 255f;
                else v = 0.14f + 0.2f * (float) (Math.sin(t * 1.6 - i * 0.42) + 1); // a calm wave while stopped
                smooth[i] += (v - smooth[i]) * (v > smooth[i] ? 0.6f : 0.16f);
                hold[i] -= dt;
                if (smooth[i] >= peak[i]) { peak[i] = smooth[i]; hold[i] = 0.35f; }
                else if (hold[i] <= 0) peak[i] = Math.max(smooth[i], peak[i] - dt * 0.9f);

                float x = i * (bw + gap);
                int col = palette(i / 15.0);
                float alpha = a != null ? 1f : 0.6f;
                // track
                paint.setColor(0x14FFFFFF);
                rect.set(x, 0, x + bw, floor);
                c.drawRoundRect(rect, r, r, paint);
                // bar, brighter at the top
                float bh = Math.max(bw, floor * smooth[i]);
                paint.setColor(0xFFFFFFFF); // full alpha: the paint's alpha would also dim the gradient
                paint.setShader(new LinearGradient(0, floor - bh, 0, floor,
                        withAlpha(lerpColor(col, 0xFFFFFFFF, 0.25f), alpha), withAlpha(col, alpha * 0.55f), Shader.TileMode.CLAMP));
                rect.set(x, floor - bh, x + bw, floor);
                c.drawRoundRect(rect, r, r, paint);
                // reflection
                float rh = Math.min(h - floor - 2, bh * 0.35f);
                paint.setShader(new LinearGradient(0, floor + 2, 0, floor + 2 + rh,
                        withAlpha(col, alpha * 0.28f), 0, Shader.TileMode.CLAMP));
                rect.set(x, floor + 2, x + bw, floor + 2 + rh);
                c.drawRoundRect(rect, r, r, paint);
                paint.setShader(null);
                // peak dot
                if (a != null && peak[i] > 0.05f) {
                    float py = Math.max(0, floor - Math.max(bw, floor * peak[i]) - bw * 0.9f);
                    paint.setColor(withAlpha(lerpColor(col, 0xFFFFFFFF, 0.5f), 0.9f));
                    rect.set(x, py, x + bw, py + bw * 0.55f);
                    c.drawRoundRect(rect, r, r, paint);
                }
            }
            nextFrame(this);
        }
    }
}

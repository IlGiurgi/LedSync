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
}

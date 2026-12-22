// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 LedSync contributors
package com.ledsync.phone;

import android.animation.TimeInterpolator;
import android.animation.ValueAnimator;
import android.annotation.SuppressLint;
import android.content.Context;
import android.graphics.Canvas;
import android.graphics.LinearGradient;
import android.graphics.Paint;
import android.graphics.Path;
import android.graphics.RectF;
import android.graphics.Shader;
import android.graphics.SweepGradient;
import android.graphics.Typeface;
import android.view.HapticFeedbackConstants;
import android.view.MotionEvent;
import android.view.VelocityTracker;
import android.view.View;
import android.view.ViewConfiguration;
import android.view.ViewGroup;
import android.widget.FrameLayout;

import static com.ledsync.phone.MainActivity.ACCENT;
import static com.ledsync.phone.MainActivity.ACCENT_2;
import static com.ledsync.phone.MainActivity.TEXT;
import static com.ledsync.phone.MainActivity.TEXT_2;

/**
 * The app's own animated controls: switches, sliders, segmented choices, icons, colour orbs,
 * the play button and the side menu. Everything moves with springs and gives a small vibration.
 */
final class Ui {
    private Ui() { }

    static float dp(View v, float x) {
        return x * v.getResources().getDisplayMetrics().density;
    }

    static boolean animationsOn() {
        return ValueAnimator.areAnimatorsEnabled();
    }

    /** A damped spring: overshoots a little and settles, like a real object. */
    static final class Spring implements TimeInterpolator {
        private final float damping, freq;

        Spring(float damping, float freq) {
            this.damping = damping;
            this.freq = freq;
        }

        @Override
        public float getInterpolation(float t) {
            if (t >= 1) return 1;
            return (float) (1 - Math.exp(-damping * t) * Math.cos(freq * Math.PI * t));
        }
    }

    static final Spring SPRING = new Spring(6.5f, 2.2f);
    static final Spring SOFT = new Spring(5f, 1.6f);

    static void tick(View v) {
        v.performHapticFeedback(HapticFeedbackConstants.CLOCK_TICK);
    }

    static void tap(View v) {
        v.performHapticFeedback(HapticFeedbackConstants.KEYBOARD_TAP);
    }

    // ================================================================ icons

    enum Icon { MENU, BACK, HOME, SPARK, PALETTE, BULB, WAVE, CLOCK, BOLT, TUNE, HELP, GLOBE, PHONE, MIC, LOOP, PLUS, NEXT, SUN, STAR, CHAIN, SEARCH, PULSE, GAUGE, MOON }

    /** Line icons drawn in code, so they are sharp at any size and can be animated. */
    static final class IconView extends View {
        private final Paint p = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final Path path = new Path();
        private final RectF r = new RectF();
        Icon icon;
        /** For MENU: 0 = three lines, 1 = back arrow. */
        float morph;

        IconView(Context c, Icon icon, int color) {
            super(c);
            this.icon = icon;
            p.setColor(color);
            p.setStyle(Paint.Style.STROKE);
            p.setStrokeCap(Paint.Cap.ROUND);
            p.setStrokeJoin(Paint.Join.ROUND);
        }

        void setColor(int c) {
            p.setColor(c);
            invalidate();
        }

        void setMorph(float m) {
            morph = m;
            invalidate();
        }

        @Override
        protected void onDraw(Canvas c) {
            float s = Math.min(getWidth() - getPaddingLeft() - getPaddingRight(), getHeight() - getPaddingTop() - getPaddingBottom());
            float cx = getPaddingLeft() + (getWidth() - getPaddingLeft() - getPaddingRight()) / 2f;
            float cy = getPaddingTop() + (getHeight() - getPaddingTop() - getPaddingBottom()) / 2f;
            draw(c, icon, cx, cy, s, p, path, r, morph);
        }

        static void draw(Canvas c, Icon icon, float cx, float cy, float s, Paint p, Path path, RectF r, float morph) {
            float u = s / 24f; // drawn on a 24-unit grid
            p.setStrokeWidth(2f * u);
            p.setStyle(Paint.Style.STROKE);
            path.reset();
            float x0 = cx - 12 * u, y0 = cy - 12 * u;
            switch (icon) {
                case MENU: {
                    // three lines that fold into an arrow pointing back
                    float m = morph;
                    c.save();
                    c.rotate(180 * m, cx, cy);
                    c.drawLine(cx - 8 * u, cy, cx + 8 * u, cy, p);
                    c.drawLine(lerp(cx - 8 * u, cx + 1 * u, m), lerp(cy - 6 * u, cy - 7 * u, m), cx + 8 * u, lerp(cy - 6 * u, cy, m), p);
                    c.drawLine(lerp(cx - 8 * u, cx + 1 * u, m), lerp(cy + 6 * u, cy + 7 * u, m), cx + 8 * u, lerp(cy + 6 * u, cy, m), p);
                    c.restore();
                    break;
                }
                case BACK:
                    c.drawLine(x0 + 5 * u, cy, x0 + 19 * u, cy, p);
                    path.moveTo(x0 + 11 * u, y0 + 6 * u);
                    path.lineTo(x0 + 5 * u, cy);
                    path.lineTo(x0 + 11 * u, y0 + 18 * u);
                    c.drawPath(path, p);
                    break;
                case HOME:
                    path.moveTo(x0 + 4 * u, y0 + 11 * u);
                    path.lineTo(cx, y0 + 4 * u);
                    path.lineTo(x0 + 20 * u, y0 + 11 * u);
                    path.moveTo(x0 + 6 * u, y0 + 9.5f * u);
                    path.lineTo(x0 + 6 * u, y0 + 20 * u);
                    path.lineTo(x0 + 18 * u, y0 + 20 * u);
                    path.lineTo(x0 + 18 * u, y0 + 9.5f * u);
                    c.drawPath(path, p);
                    break;
                case SPARK:
                    star4(path, x0 + 10 * u, y0 + 13 * u, 7 * u);
                    star4(path, x0 + 18 * u, y0 + 6 * u, 3.2f * u);
                    c.drawPath(path, p);
                    break;
                case PALETTE:
                    c.drawCircle(cx, cy, 8.5f * u, p);
                    p.setStyle(Paint.Style.FILL);
                    c.drawCircle(cx - 3.5f * u, cy - 2.5f * u, 1.4f * u, p);
                    c.drawCircle(cx + 1 * u, cy - 4.5f * u, 1.4f * u, p);
                    c.drawCircle(cx + 4.5f * u, cy - 0.5f * u, 1.4f * u, p);
                    c.drawCircle(cx - 1.5f * u, cy + 4 * u, 2 * u, p);
                    break;
                case BULB:
                    path.addCircle(cx, y0 + 10 * u, 6 * u, Path.Direction.CW);
                    c.drawPath(path, p);
                    c.drawLine(x0 + 9.5f * u, y0 + 18 * u, x0 + 14.5f * u, y0 + 18 * u, p);
                    c.drawLine(x0 + 10.5f * u, y0 + 21 * u, x0 + 13.5f * u, y0 + 21 * u, p);
                    break;
                case WAVE: {
                    float[] h = {4, 9, 14, 8, 5};
                    for (int i = 0; i < 5; i++) {
                        float x = x0 + (4 + i * 4) * u;
                        c.drawLine(x, cy - h[i] / 2 * u, x, cy + h[i] / 2 * u, p);
                    }
                    break;
                }
                case CLOCK:
                    c.drawCircle(cx, cy, 8.5f * u, p);
                    c.drawLine(cx, cy, cx, cy - 5 * u, p);
                    c.drawLine(cx, cy, cx + 3.5f * u, cy + 2 * u, p);
                    break;
                case BOLT:
                    p.setStyle(Paint.Style.FILL);
                    path.moveTo(x0 + 13.5f * u, y0 + 2.5f * u);
                    path.lineTo(x0 + 5 * u, y0 + 13.5f * u);
                    path.lineTo(x0 + 11.5f * u, y0 + 13.5f * u);
                    path.lineTo(x0 + 10.5f * u, y0 + 21.5f * u);
                    path.lineTo(x0 + 19 * u, y0 + 10.5f * u);
                    path.lineTo(x0 + 12.5f * u, y0 + 10.5f * u);
                    path.close();
                    c.drawPath(path, p);
                    break;
                case TUNE:
                    for (int i = 0; i < 3; i++) {
                        float y = y0 + (6 + i * 6) * u, k = x0 + (i == 1 ? 15 : 8) * u;
                        c.drawLine(x0 + 4 * u, y, x0 + 20 * u, y, p);
                        p.setStyle(Paint.Style.FILL);
                        c.drawCircle(k, y, 2.4f * u, p);
                        p.setStyle(Paint.Style.STROKE);
                    }
                    break;
                case HELP:
                    c.drawCircle(cx, cy, 8.5f * u, p);
                    r.set(cx - 3 * u, cy - 6 * u, cx + 3 * u, cy);
                    path.addArc(r, 180, 250);
                    path.lineTo(cx, cy + 1.5f * u);
                    c.drawPath(path, p);
                    p.setStyle(Paint.Style.FILL);
                    c.drawCircle(cx, cy + 4.5f * u, 1.2f * u, p);
                    break;
                case GLOBE:
                    c.drawCircle(cx, cy, 8.5f * u, p);
                    r.set(cx - 4 * u, cy - 8.5f * u, cx + 4 * u, cy + 8.5f * u);
                    c.drawOval(r, p);
                    c.drawLine(cx - 8.5f * u, cy, cx + 8.5f * u, cy, p);
                    break;
                case PHONE:
                    r.set(x0 + 7 * u, y0 + 3 * u, x0 + 17 * u, y0 + 21 * u);
                    c.drawRoundRect(r, 2.5f * u, 2.5f * u, p);
                    c.drawLine(cx - 1.5f * u, y0 + 18 * u, cx + 1.5f * u, y0 + 18 * u, p);
                    break;
                case MIC:
                    r.set(cx - 3.5f * u, y0 + 3 * u, cx + 3.5f * u, y0 + 14 * u);
                    c.drawRoundRect(r, 3.5f * u, 3.5f * u, p);
                    r.set(cx - 6.5f * u, y0 + 5 * u, cx + 6.5f * u, y0 + 17 * u);
                    c.drawArc(r, 20, 140, false, p);
                    c.drawLine(cx, y0 + 17 * u, cx, y0 + 21 * u, p);
                    break;
                case LOOP:
                    r.set(cx - 7.5f * u, cy - 7.5f * u, cx + 7.5f * u, cy + 7.5f * u);
                    c.drawArc(r, -60, 290, false, p);
                    path.moveTo(cx + 7.5f * u, cy - 10 * u);
                    path.lineTo(cx + 4.2f * u, cy - 6.4f * u);
                    path.lineTo(cx + 9 * u, cy - 4.5f * u);
                    c.drawPath(path, p);
                    break;
                case PLUS:
                    c.drawLine(cx - 7 * u, cy, cx + 7 * u, cy, p);
                    c.drawLine(cx, cy - 7 * u, cx, cy + 7 * u, p);
                    break;
                case NEXT:
                    p.setStyle(Paint.Style.FILL);
                    path.moveTo(x0 + 5 * u, y0 + 5 * u);
                    path.lineTo(x0 + 16 * u, cy);
                    path.lineTo(x0 + 5 * u, y0 + 19 * u);
                    path.close();
                    c.drawPath(path, p);
                    r.set(x0 + 16.5f * u, y0 + 5 * u, x0 + 19.5f * u, y0 + 19 * u);
                    c.drawRoundRect(r, 1.2f * u, 1.2f * u, p);
                    break;
                case SUN:
                    c.drawCircle(cx, cy, 4 * u, p);
                    for (int i = 0; i < 8; i++) {
                        double a = i * Math.PI / 4;
                        c.drawLine(cx + (float) Math.cos(a) * 7 * u, cy + (float) Math.sin(a) * 7 * u,
                                cx + (float) Math.cos(a) * 9.5f * u, cy + (float) Math.sin(a) * 9.5f * u, p);
                    }
                    break;
                case STAR:
                    for (int i = 0; i < 10; i++) {
                        double a = -Math.PI / 2 + i * Math.PI / 5;
                        float rr = (i % 2 == 0 ? 9 : 4) * u;
                        float x = cx + (float) Math.cos(a) * rr, y = cy + 1 * u + (float) Math.sin(a) * rr;
                        if (i == 0) path.moveTo(x, y); else path.lineTo(x, y);
                    }
                    path.close();
                    p.setStyle(Paint.Style.FILL);
                    c.drawPath(path, p);
                    break;
                case CHAIN:
                    r.set(x0 + 2 * u, y0 + 8 * u, x0 + 13 * u, y0 + 16 * u);
                    c.drawRoundRect(r, 4 * u, 4 * u, p);
                    r.set(x0 + 11 * u, y0 + 8 * u, x0 + 22 * u, y0 + 16 * u);
                    c.drawRoundRect(r, 4 * u, 4 * u, p);
                    break;
                case SEARCH:
                    c.drawCircle(x0 + 10.5f * u, y0 + 10.5f * u, 6 * u, p);
                    c.drawLine(x0 + 15 * u, y0 + 15 * u, x0 + 20 * u, y0 + 20 * u, p);
                    break;
                case PULSE:
                    path.moveTo(x0 + 2 * u, cy);
                    path.lineTo(x0 + 7 * u, cy);
                    path.lineTo(x0 + 10 * u, y0 + 5 * u);
                    path.lineTo(x0 + 14 * u, y0 + 19 * u);
                    path.lineTo(x0 + 17 * u, cy);
                    path.lineTo(x0 + 22 * u, cy);
                    c.drawPath(path, p);
                    break;
                case GAUGE:
                    r.set(cx - 9 * u, cy - 7 * u, cx + 9 * u, cy + 11 * u);
                    c.drawArc(r, 150, 240, false, p);
                    c.drawLine(cx, cy + 2 * u, cx + 4.5f * u, cy - 3 * u, p);
                    break;
                case MOON:
                    path.addCircle(cx, cy, 8.5f * u, Path.Direction.CW);
                    Path cut = new Path();
                    cut.addCircle(cx + 5 * u, cy - 4 * u, 7 * u, Path.Direction.CW);
                    path.op(cut, Path.Op.DIFFERENCE);
                    c.drawPath(path, p);
                    break;
                default:
                    break;
            }
            p.setStyle(Paint.Style.STROKE);
        }

        private static float lerp(float a, float b, float t) {
            return a + (b - a) * t;
        }

        private static void star4(Path path, float cx, float cy, float r) {
            float k = r * 0.28f;
            path.moveTo(cx, cy - r);
            path.quadTo(cx + k, cy - k, cx + r, cy);
            path.quadTo(cx + k, cy + k, cx, cy + r);
            path.quadTo(cx - k, cy + k, cx - r, cy);
            path.quadTo(cx - k, cy - k, cx, cy - r);
            path.close();
        }
    }

    // ================================================================ switch

    interface OnToggle { void changed(boolean on); }

    /** On/off switch whose knob slides with a spring and stretches while it moves. */
    static final class Toggle extends View {
        private final Paint p = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final RectF r = new RectF();
        private boolean checked;
        private float pos; // 0 off .. 1 on (springy)
        private float stretch;
        private ValueAnimator anim;
        OnToggle listener;

        Toggle(Context c, boolean on) {
            super(c);
            checked = on;
            pos = on ? 1 : 0;
            setClickable(true);
            setOnClickListener(v -> {
                tap(this);
                setChecked(!checked, true);
            });
        }

        boolean isChecked() {
            return checked;
        }

        void setChecked(boolean on) {
            setChecked(on, false);
        }

        private void setChecked(boolean on, boolean fromUser) {
            if (on == checked) return;
            checked = on;
            float from = pos, to = on ? 1 : 0;
            if (anim != null) anim.cancel();
            if (!animationsOn() || !isAttachedToWindow()) {
                pos = to;
                invalidate();
            } else {
                anim = ValueAnimator.ofFloat(0, 1);
                anim.setDuration(420);
                anim.setInterpolator(SPRING);
                anim.addUpdateListener(a -> {
                    float f = (float) a.getAnimatedValue();
                    pos = from + (to - from) * f;
                    stretch = (float) Math.sin(Math.min(1, a.getAnimatedFraction() * 1.6) * Math.PI);
                    invalidate();
                });
                anim.start();
            }
            if (listener != null) listener.changed(on);
        }

        @Override
        protected void onMeasure(int w, int h) {
            setMeasuredDimension((int) dp(this, 52), (int) dp(this, 32));
        }

        @Override
        protected void onDraw(Canvas c) {
            float w = getWidth(), h = getHeight();
            float th = dp(this, 28), top = (h - th) / 2;
            r.set(0, top, w, top + th);
            float k = Math.max(0, Math.min(1, pos));
            p.setShader(null);
            p.setColor(0x2EFFFFFF);
            c.drawRoundRect(r, th / 2, th / 2, p);
            if (k > 0) {
                p.setShader(new LinearGradient(0, 0, w, 0, ACCENT, ACCENT_2, Shader.TileMode.CLAMP));
                p.setAlpha((int) (255 * k));
                c.drawRoundRect(r, th / 2, th / 2, p);
                p.setShader(null);
                p.setAlpha(255);
            }
            float kr = th / 2 - dp(this, 3);
            float travel = w - th;
            float x = th / 2 + travel * pos;
            float sw = dp(this, 7) * stretch;
            p.setColor(0x40000000);
            r.set(x - kr - sw / 2, h / 2 - kr + dp(this, 1), x + kr + sw / 2, h / 2 + kr + dp(this, 1));
            c.drawRoundRect(r, kr, kr, p);
            p.setColor(LiveViews.lerpColor(0xFFCFD2DF, 0xFFFFFFFF, k));
            r.offset(0, -dp(this, 1));
            c.drawRoundRect(r, kr, kr, p);
        }
    }

    // ================================================================ slider

    interface OnValue { void changed(int v, boolean fromUser); }
    interface Format { String format(int v); }

    /**
     * Slider: the knob grows and shows the value in a bubble while touched, the track thickens,
     * small vibrations mark the steps, and a tap jumps there with a spring.
     */
    static final class Slider extends View {
        private final Paint p = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final Paint tp = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final RectF r = new RectF();
        final int min, max;
        private int value;
        private float shown;        // drawn position, animates toward value
        private float active;       // 0..1 while touched
        private ValueAnimator activeAnim, moveAnim;
        private float downX, downY;
        private boolean dragging, decided;
        private final int slop;
        Format format = String::valueOf;
        OnValue listener;
        Runnable onRelease;
        boolean showBubble = true;

        Slider(Context c, int min, int max, int value) {
            super(c);
            this.min = min;
            this.max = Math.max(min + 1, max);
            this.value = clamp(value);
            this.shown = this.value;
            slop = ViewConfiguration.get(c).getScaledTouchSlop();
            tp.setColor(0xFF111318);
            tp.setTextAlign(Paint.Align.CENTER);
            tp.setTypeface(Typeface.create("sans-serif-medium", Typeface.NORMAL));
            setClickable(true);
        }

        int getValue() {
            return value;
        }

        /** Set from code (another copy of the same setting moved): the listener hears it with fromUser false. */
        void setValue(int v) {
            value = clamp(v);
            shown = value;
            invalidate();
            if (listener != null) listener.changed(value, false);
        }

        private int clamp(int v) {
            return Math.max(min, Math.min(max, v));
        }

        @Override
        protected void onMeasure(int w, int h) {
            setMeasuredDimension(MeasureSpec.getSize(w), (int) dp(this, 52));
        }

        private float pad() {
            return dp(this, 14);
        }

        private int valueAt(float x) {
            float f = (x - pad()) / (getWidth() - 2 * pad());
            return clamp(Math.round(min + f * (max - min)));
        }

        private void setActive(boolean on) {
            if (activeAnim != null) activeAnim.cancel();
            if (!animationsOn()) { active = on ? 1 : 0; invalidate(); return; }
            activeAnim = ValueAnimator.ofFloat(active, on ? 1 : 0);
            activeAnim.setDuration(on ? 260 : 380);
            activeAnim.setInterpolator(on ? SPRING : Motion.EASE_OUT);
            activeAnim.addUpdateListener(a -> { active = (float) a.getAnimatedValue(); invalidate(); });
            activeAnim.start();
        }

        private void change(int v, boolean animate) {
            v = clamp(v);
            if (v == value) return;
            int steps = max - min;
            // a tick on every step for short ranges, every tenth for long ones, and at both ends
            int bucket = steps <= 30 ? 1 : Math.max(1, steps / 10);
            if ((v - min) / bucket != (value - min) / bucket || v == min || v == max) tick(this);
            value = v;
            if (animate && animationsOn()) {
                if (moveAnim != null) moveAnim.cancel();
                moveAnim = ValueAnimator.ofFloat(shown, v);
                moveAnim.setDuration(380);
                moveAnim.setInterpolator(SPRING);
                moveAnim.addUpdateListener(a -> { shown = (float) a.getAnimatedValue(); invalidate(); });
                moveAnim.start();
            } else {
                shown = v;
                invalidate();
            }
            if (listener != null) listener.changed(v, true);
        }

        @SuppressLint("ClickableViewAccessibility")
        @Override
        public boolean onTouchEvent(MotionEvent e) {
            if (!isEnabled()) return false;
            switch (e.getActionMasked()) {
                case MotionEvent.ACTION_DOWN:
                    downX = e.getX();
                    downY = e.getY();
                    dragging = false;
                    decided = false;
                    return true;
                case MotionEvent.ACTION_MOVE: {
                    float dx = Math.abs(e.getX() - downX), dy = Math.abs(e.getY() - downY);
                    if (!decided && (dx > slop || dy > slop)) {
                        decided = true;
                        if (dx >= dy) {
                            dragging = true;
                            getParent().requestDisallowInterceptTouchEvent(true);
                            setActive(true);
                            if (moveAnim != null) moveAnim.cancel();
                        } else {
                            return false; // a vertical swipe scrolls the page
                        }
                    }
                    if (dragging) change(valueAt(e.getX()), false);
                    return true;
                }
                case MotionEvent.ACTION_UP:
                    if (!dragging && !decided) {
                        setActive(true);
                        change(valueAt(e.getX()), true);
                        postDelayed(() -> setActive(false), 450);
                    } else if (dragging) {
                        setActive(false);
                    }
                    if (onRelease != null) onRelease.run();
                    getParent().requestDisallowInterceptTouchEvent(false);
                    return true;
                case MotionEvent.ACTION_CANCEL:
                    if (dragging) setActive(false);
                    return true;
                default:
                    return true;
            }
        }

        @Override
        protected void onDraw(Canvas c) {
            float w = getWidth(), h = getHeight(), pd = pad();
            float cy = h - dp(this, 16);
            float th = dp(this, 6) + dp(this, 4) * active;
            float f = (shown - min) / (float) (max - min);
            float x = pd + f * (w - 2 * pd);
            r.set(pd, cy - th / 2, w - pd, cy + th / 2);
            p.setShader(null);
            p.setColor(0x26FFFFFF);
            c.drawRoundRect(r, th / 2, th / 2, p);
            r.set(pd, cy - th / 2, Math.max(pd + th, x), cy + th / 2);
            p.setColor(0xFFFFFFFF); // full alpha, or the gradient is drawn faded
            p.setShader(new LinearGradient(pd, 0, w - pd, 0, ACCENT, ACCENT_2, Shader.TileMode.CLAMP));
            c.drawRoundRect(r, th / 2, th / 2, p);
            p.setShader(null);
            // halo, then knob
            if (active > 0) {
                p.setColor(LiveViews.withAlpha(LiveViews.lerpColor(ACCENT, ACCENT_2, f), 0.28f * Math.min(1, active)));
                c.drawCircle(x, cy, dp(this, 13) + dp(this, 9) * active, p);
            }
            float kr = dp(this, 9) + dp(this, 3) * active;
            p.setColor(0x55000000);
            c.drawCircle(x, cy + dp(this, 1.5f), kr, p);
            p.setColor(0xFFFFFFFF);
            c.drawCircle(x, cy, kr, p);
            // value bubble above the knob
            if (showBubble && active > 0.02f) {
                String s = format.format(value);
                tp.setTextSize(dp(this, 12));
                float tw = tp.measureText(s) + dp(this, 16);
                float bh = dp(this, 20) * Math.min(1.1f, active);
                float by = Math.max(0, cy - kr - dp(this, 3) - bh);
                float bx = Math.max(tw / 2, Math.min(w - tw / 2, x));
                c.save();
                c.scale(Math.min(1, active), Math.min(1, active), x, cy - kr);
                r.set(bx - tw / 2, by, bx + tw / 2, by + bh);
                p.setColor(0xFFFFFFFF);
                c.drawRoundRect(r, bh / 2, bh / 2, p);
                tp.setAlpha((int) (255 * Math.min(1, active)));
                c.drawText(s, bx, by + bh / 2 + dp(this, 4), tp);
                c.restore();
            }
        }
    }

    // ================================================================ segmented choice

    interface OnPick { void picked(int index); }

    /** A row of choices with a highlight that slides to the one picked. */
    static final class Segmented extends View {
        private final Paint p = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final Paint tp = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final RectF r = new RectF();
        private final String[] labels;
        private int selected;
        private float pos;
        private float squash;
        private ValueAnimator anim;
        OnPick listener;

        Segmented(Context c, String[] labels, int selected) {
            super(c);
            this.labels = labels;
            this.selected = Math.max(0, Math.min(labels.length - 1, selected));
            pos = this.selected;
            tp.setTextAlign(Paint.Align.CENTER);
            tp.setTypeface(Typeface.create("sans-serif-medium", Typeface.NORMAL));
            setClickable(true);
        }

        void select(int i, boolean fromUser) {
            if (i == selected) return;
            float from = pos;
            selected = i;
            if (anim != null) anim.cancel();
            if (animationsOn()) {
                anim = ValueAnimator.ofFloat(0, 1);
                anim.setDuration(460);
                anim.setInterpolator(SPRING);
                anim.addUpdateListener(a -> {
                    pos = from + (selected - from) * (float) a.getAnimatedValue();
                    squash = (float) Math.sin(Math.min(1, a.getAnimatedFraction() * 1.5) * Math.PI);
                    invalidate();
                });
                anim.start();
            } else {
                pos = i;
                invalidate();
            }
            if (fromUser) {
                tap(this);
                if (listener != null) listener.picked(i);
            }
        }

        @Override
        protected void onMeasure(int w, int h) {
            setMeasuredDimension(MeasureSpec.getSize(w), (int) dp(this, 46));
        }

        @SuppressLint("ClickableViewAccessibility")
        @Override
        public boolean onTouchEvent(MotionEvent e) {
            if (e.getActionMasked() == MotionEvent.ACTION_UP) {
                int i = (int) (e.getX() / (getWidth() / (float) labels.length));
                select(Math.max(0, Math.min(labels.length - 1, i)), true);
            }
            return true;
        }

        @Override
        protected void onDraw(Canvas c) {
            float w = getWidth(), h = getHeight(), pd = dp(this, 4);
            r.set(0, 0, w, h);
            p.setColor(0xFF13151E);
            c.drawRoundRect(r, dp(this, 14), dp(this, 14), p);
            float cw = (w - 2 * pd) / labels.length;
            float x = pd + pos * cw;
            float grow = dp(this, 6) * squash;
            r.set(x - grow / 2, pd + grow * 0.15f, x + cw + grow / 2, h - pd - grow * 0.15f);
            p.setShader(new LinearGradient(r.left, 0, r.right, 0, LiveViews.withAlpha(ACCENT, 0.85f), LiveViews.withAlpha(ACCENT_2, 0.85f), Shader.TileMode.CLAMP));
            c.drawRoundRect(r, dp(this, 11), dp(this, 11), p);
            p.setShader(null);
            tp.setTextSize(dp(this, 13));
            for (int i = 0; i < labels.length; i++) {
                float near = Math.max(0, 1 - Math.abs(pos - i));
                tp.setColor(LiveViews.lerpColor(TEXT_2, 0xFFFFFFFF, near));
                String s = labels[i];
                float max = cw - dp(this, 8);
                while (tp.measureText(s) > max && s.length() > 2) s = s.substring(0, s.length() - 2) + "…";
                c.drawText(s, pd + cw * i + cw / 2, h / 2 + dp(this, 4.5f), tp);
            }
        }
    }

    // ================================================================ colour orb

    /** A round swatch of a gradient; the chosen one gets a ring that springs in. */
    static final class Orb extends View {
        private final Paint p = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final int[] colors;
        private float sel;
        private ValueAnimator anim;
        private SweepGradient shader;
        private float rot;

        Orb(Context c, int[] colors, boolean selected) {
            super(c);
            int[] cs = new int[colors.length + 1];
            for (int i = 0; i < colors.length; i++) cs[i] = 0xFF000000 | colors[i];
            cs[colors.length] = cs[0];
            this.colors = cs;
            sel = selected ? 1 : 0;
            setClickable(true);
        }

        void setSelected2(boolean on) {
            float to = on ? 1 : 0;
            if (to == sel) return;
            if (anim != null) anim.cancel();
            if (!animationsOn()) { sel = to; invalidate(); return; }
            anim = ValueAnimator.ofFloat(sel, to);
            anim.setDuration(on ? 520 : 260);
            anim.setInterpolator(on ? SPRING : Motion.EASE_OUT);
            anim.addUpdateListener(a -> { sel = (float) a.getAnimatedValue(); invalidate(); });
            anim.start();
        }

        @Override
        protected void onDraw(Canvas c) {
            float w = getWidth(), h = getHeight(), cx = w / 2, cy = h / 2;
            float R = Math.min(w, h) / 2 - dp(this, 5);
            if (shader == null) shader = new SweepGradient(cx, cy, colors, null);
            // the chosen one turns slowly
            if (sel > 0.5f) { rot += 0.6f; postInvalidateDelayed(33); }
            android.graphics.Matrix m = new android.graphics.Matrix();
            m.setRotate(200 + rot, cx, cy);
            shader.setLocalMatrix(m);
            p.setStyle(Paint.Style.FILL);
            p.setColor(0xFFFFFFFF); // the ring of a just-unselected orb leaves the paint transparent
            p.setShader(shader);
            float s = 0.92f - 0.1f * sel;
            c.drawCircle(cx, cy, R * s, p);
            p.setShader(null);
            // soft shine
            p.setShader(new LinearGradient(0, cy - R, 0, cy + R, 0x33FFFFFF, 0x00FFFFFF, Shader.TileMode.CLAMP));
            c.drawCircle(cx, cy, R * s, p);
            p.setShader(null);
            if (sel > 0.01f) {
                p.setStyle(Paint.Style.STROKE);
                p.setStrokeWidth(dp(this, 2.5f));
                p.setColor(LiveViews.withAlpha(0xFFFFFFFF, Math.min(1, sel)));
                c.drawCircle(cx, cy, R * (0.82f + 0.18f * sel), p);
                p.setStyle(Paint.Style.FILL);
            }
        }
    }

    // ================================================================ play button

    /** Round play/pause button: the icon morphs, the glow pumps with the bass, a ring spreads on beats. */
    static final class PlayButton extends View {
        private final Paint p = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final Path path = new Path();
        private final RectF r = new RectF();
        private boolean on;
        private float onT, level, ring = -1, t;
        private long last;
        private boolean lastPeak;

        PlayButton(Context c) {
            super(c);
            setClickable(true);
        }

        void setOn(boolean on) {
            this.on = on;
            invalidate();
        }

        @Override
        protected void onDraw(Canvas c) {
            long now = android.os.SystemClock.uptimeMillis();
            float dt = last == 0 ? 0.016f : Math.min(0.1f, (now - last) / 1000f);
            last = now;
            t += dt;
            onT = Math.max(0, Math.min(1, onT + (on ? dt : -dt) / 0.35f));
            float e = onT * onT * (3 - 2 * onT);
            float target = LiveViews.bass();
            level += (target - level) * (target > level ? 0.5f : 0.12f);
            AudioAnalyzer a = LiveViews.listening() ? CaptureService.analyzer : null;
            boolean peak = a != null && a.lastPeak;
            if (peak && !lastPeak && ring < 0) ring = 0;
            lastPeak = peak;
            if (ring >= 0) { ring += dt / 0.7f; if (ring >= 1) ring = -1; }

            float w = getWidth(), h = getHeight(), cx = w / 2, cy = h / 2;
            float R = Math.min(w, h) / 2 * 0.74f;
            int c0 = LiveViews.palette(0), c2 = LiveViews.palette(1);
            // glow
            float ga = 0.18f + 0.25f * e + 0.35f * level * e;
            p.setShader(new android.graphics.RadialGradient(cx, cy, R * 1.35f, new int[]{LiveViews.withAlpha(LiveViews.lerpColor(ACCENT_2, c0, 0.4f), ga), 0},
                    null, Shader.TileMode.CLAMP));
            c.drawCircle(cx, cy, R * 1.35f, p);
            p.setShader(null);
            if (ring >= 0) {
                p.setStyle(Paint.Style.STROKE);
                p.setStrokeWidth(dp(this, 2));
                p.setColor(LiveViews.withAlpha(LiveViews.lerpColor(c0, c2, ring), (1 - ring) * 0.8f));
                c.drawCircle(cx, cy, R * (1 + 0.32f * ring), p);
                p.setStyle(Paint.Style.FILL);
            }
            float s = R * (1 + 0.05f * level * e);
            p.setColor(0xFFFFFFFF); // the beat ring leaves the paint semi-transparent
            p.setShader(new LinearGradient(cx - s, cy - s, cx + s, cy + s, ACCENT, ACCENT_2, Shader.TileMode.CLAMP));
            c.drawCircle(cx, cy, s, p);
            p.setShader(null);
            // icon: triangle morphing into two bars
            p.setColor(0xFFFFFFFF);
            float is = R * 0.42f;
            if (e < 1) {
                p.setAlpha((int) (255 * (1 - e)));
                c.save();
                c.scale(1 - 0.5f * e, 1 - 0.5f * e, cx, cy);
                path.reset();
                path.moveTo(cx - is * 0.6f, cy - is);
                path.lineTo(cx + is * 0.95f, cy);
                path.lineTo(cx - is * 0.6f, cy + is);
                path.close();
                c.drawPath(path, p);
                c.restore();
            }
            if (e > 0) {
                p.setAlpha((int) (255 * e));
                float bw = is * 0.42f, bh = is * (0.5f + 0.5f * e);
                r.set(cx - is * 0.62f, cy - bh, cx - is * 0.62f + bw, cy + bh);
                c.drawRoundRect(r, bw / 2, bw / 2, p);
                r.set(cx + is * 0.62f - bw, cy - bh, cx + is * 0.62f, cy + bh);
                c.drawRoundRect(r, bw / 2, bw / 2, p);
            }
            p.setAlpha(255);
            if (on || onT > 0) LiveViews.nextFrame(this);
        }
    }

    // ================================================================ side menu

    /**
     * Holds the page, a dark veil and the side menu. Opening slides the menu in and pushes the page
     * back a little; the menu can be dragged closed and follows the finger.
     */
    static final class Drawer extends FrameLayout {
        final View content, scrim;
        final ViewGroup panel;
        private float open;
        private ValueAnimator anim;
        private VelocityTracker vt;
        private float downX, downOpen;
        private boolean dragging;
        private final int slop;
        interface OnSlide { void slide(float open); }
        OnSlide onSlide;

        Drawer(Context c, View content, ViewGroup panel) {
            super(c);
            this.content = content;
            this.panel = panel;
            slop = ViewConfiguration.get(c).getScaledTouchSlop();
            addView(content, new LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.MATCH_PARENT));
            scrim = new View(c);
            scrim.setBackgroundColor(0xCC05060A);
            scrim.setAlpha(0);
            scrim.setVisibility(GONE);
            scrim.setOnClickListener(v -> close());
            addView(scrim, new LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.MATCH_PARENT));
            addView(panel, new LayoutParams((int) (300 * getResources().getDisplayMetrics().density), LayoutParams.MATCH_PARENT));
            panel.setVisibility(INVISIBLE);
        }

        boolean isOpen() {
            return open > 0.5f;
        }

        void openMenu() {
            settle(1, 0);
            // the menu entries slide in one after the other
            if (animationsOn()) {
                for (int i = 0; i < panel.getChildCount(); i++) {
                    View v = panel.getChildAt(i);
                    v.setAlpha(0);
                    v.setTranslationX(-dp(this, 24));
                    v.animate().alpha(1).translationX(0).setStartDelay(40L + 22L * i).setDuration(380).setInterpolator(Motion.EASE_OUT).start();
                }
            }
        }

        void close() {
            settle(0, 0);
        }

        private void apply(float o) {
            open = o;
            float pw = panel.getWidth() > 0 ? panel.getWidth() : dp(this, 300);
            panel.setVisibility(o > 0 ? VISIBLE : INVISIBLE);
            scrim.setVisibility(o > 0 ? VISIBLE : GONE);
            panel.setTranslationX((o - 1) * pw);
            scrim.setAlpha(Math.max(0, Math.min(1, o)));
            content.setTranslationX(o * dp(this, 60));
            float sc = 1 - 0.07f * Math.max(0, Math.min(1, o));
            content.setScaleX(sc);
            content.setScaleY(sc);
            if (onSlide != null) onSlide.slide(Math.max(0, Math.min(1, o)));
        }

        private void settle(float to, float velocity) {
            if (anim != null) anim.cancel();
            if (!animationsOn()) { apply(to); return; }
            anim = ValueAnimator.ofFloat(open, to);
            anim.setDuration(to > open ? 460 : 300);
            anim.setInterpolator(to > open ? SOFT : Motion.EASE_OUT);
            anim.addUpdateListener(a -> apply((float) a.getAnimatedValue()));
            anim.start();
        }

        @Override
        public boolean onInterceptTouchEvent(MotionEvent e) {
            if (open <= 0) return false;
            switch (e.getActionMasked()) {
                case MotionEvent.ACTION_DOWN:
                    downX = e.getX();
                    downOpen = open;
                    dragging = false;
                    return false;
                case MotionEvent.ACTION_MOVE:
                    if (!dragging && Math.abs(e.getX() - downX) > slop) {
                        dragging = true;
                        if (anim != null) anim.cancel();
                        vt = VelocityTracker.obtain();
                        return true;
                    }
                    return false;
                default:
                    return false;
            }
        }

        @SuppressLint("ClickableViewAccessibility")
        @Override
        public boolean onTouchEvent(MotionEvent e) {
            if (!dragging) return super.onTouchEvent(e);
            if (vt != null) vt.addMovement(e);
            float pw = panel.getWidth();
            switch (e.getActionMasked()) {
                case MotionEvent.ACTION_MOVE:
                    apply(Math.max(0, Math.min(1, downOpen + (e.getX() - downX) / pw)));
                    return true;
                case MotionEvent.ACTION_UP:
                case MotionEvent.ACTION_CANCEL: {
                    float v = 0;
                    if (vt != null) { vt.computeCurrentVelocity(1000); v = vt.getXVelocity(); vt.recycle(); vt = null; }
                    dragging = false;
                    boolean keep = Math.abs(v) > dp(this, 400) ? v > 0 : open > 0.5f;
                    settle(keep ? 1 : 0, v);
                    return true;
                }
                default:
                    return true;
            }
        }
    }
}

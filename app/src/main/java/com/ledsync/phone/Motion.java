// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 LedSync contributors
package com.ledsync.phone;

import android.animation.LayoutTransition;
import android.annotation.SuppressLint;
import android.content.res.ColorStateList;
import android.graphics.drawable.Drawable;
import android.graphics.drawable.GradientDrawable;
import android.graphics.drawable.RippleDrawable;
import android.view.HapticFeedbackConstants;
import android.view.MotionEvent;
import android.view.View;
import android.view.ViewGroup;
import android.view.animation.DecelerateInterpolator;
import android.view.animation.OvershootInterpolator;
import android.view.animation.PathInterpolator;

/** Small animation helpers shared by the screens: press feedback, entrances, ripples, layout changes. */
final class Motion {
    private Motion() { }

    /** Material "emphasized decelerate": fast start, long soft landing. */
    static final PathInterpolator EASE_OUT = new PathInterpolator(0.05f, 0.7f, 0.1f, 1f);

    /** Shrinks the view a little while the finger is on it and springs it back on release. */
    @SuppressLint("ClickableViewAccessibility")
    static <V extends View> V press(V v) {
        v.setOnTouchListener((view, e) -> {
            switch (e.getActionMasked()) {
                case MotionEvent.ACTION_DOWN:
                    view.animate().scaleX(0.95f).scaleY(0.95f).setDuration(110)
                            .setInterpolator(new DecelerateInterpolator()).start();
                    break;
                case MotionEvent.ACTION_UP:
                    view.performHapticFeedback(HapticFeedbackConstants.KEYBOARD_TAP);
                    // fall through
                case MotionEvent.ACTION_CANCEL:
                    view.animate().scaleX(1f).scaleY(1f).setDuration(380)
                            .setInterpolator(new OvershootInterpolator(3f)).start();
                    break;
                default:
                    break;
            }
            return false; // the normal click still happens
        });
        return v;
    }

    /** A background with a soft white ripple on touch, clipped to the same rounded shape. */
    static Drawable ripple(GradientDrawable shape) {
        return new RippleDrawable(ColorStateList.valueOf(0x30FFFFFF), shape, shape);
    }

    /** Slides and fades the children of a column in, one after the other. */
    static void enterStaggered(ViewGroup column, float distancePx) {
        for (int i = 0; i < column.getChildCount(); i++) {
            View c = column.getChildAt(i);
            c.setAlpha(0f);
            c.setTranslationY(distancePx);
            c.animate().alpha(1f).translationY(0).setStartDelay(60L + 55L * i).setDuration(520)
                    .setInterpolator(EASE_OUT).start();
        }
    }

    /** Short "pop" when something is chosen. */
    static void pop(View v) {
        v.animate().cancel();
        v.setScaleX(0.92f);
        v.setScaleY(0.92f);
        v.animate().scaleX(1f).scaleY(1f).setDuration(420).setInterpolator(new OvershootInterpolator(4f)).start();
    }

    /** Animates size changes and views appearing/disappearing inside this group (sections opening, rows added). */
    static void animateLayout(ViewGroup g) {
        LayoutTransition t = new LayoutTransition();
        t.enableTransitionType(LayoutTransition.CHANGING);
        t.setDuration(260);
        t.setInterpolator(LayoutTransition.CHANGING, EASE_OUT);
        t.setInterpolator(LayoutTransition.CHANGE_APPEARING, EASE_OUT);
        t.setInterpolator(LayoutTransition.CHANGE_DISAPPEARING, EASE_OUT);
        g.setLayoutTransition(t);
    }
}

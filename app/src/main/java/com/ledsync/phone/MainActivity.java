// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 LedSync contributors
package com.ledsync.phone;

import android.Manifest;
import android.app.Activity;
import android.content.Context;
import android.content.Intent;
import android.content.SharedPreferences;
import android.content.pm.PackageManager;
import android.content.res.ColorStateList;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.Paint;
import android.graphics.RectF;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.media.projection.MediaProjectionConfig;
import android.media.projection.MediaProjectionManager;
import android.net.nsd.NsdManager;
import android.net.nsd.NsdServiceInfo;
import android.os.Build;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.text.InputType;
import android.view.Gravity;
import android.view.View;
import android.view.ViewGroup;
import android.widget.AdapterView;
import android.widget.ArrayAdapter;
import android.widget.EditText;
import android.widget.FrameLayout;
import android.widget.HorizontalScrollView;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.SeekBar;
import android.widget.Spinner;
import android.widget.Switch;
import android.widget.TextView;
import android.widget.Toast;

import org.json.JSONArray;
import org.json.JSONObject;

import java.io.ByteArrayOutputStream;
import java.io.InputStream;
import java.io.OutputStream;
import java.net.HttpURLConnection;
import java.net.URL;
import java.nio.charset.StandardCharsets;
import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;

public class MainActivity extends Activity {
    private static final int REQ_PERMS = 1;
    private static final int REQ_CAPTURE = 2;

    // ---- palette
    static final int BG = 0xFF0E1016;
    static final int CARD = 0xFF181B24;
    static final int CARD_2 = 0xFF222633;
    static final int TEXT = 0xFFEDEEF3;
    static final int TEXT_2 = 0xFF9AA0B4;
    static final int ACCENT = 0xFF8B5CF6;
    static final int ACCENT_2 = 0xFFEC4899;

    private SharedPreferences prefs;
    private final EffectPreview preview = new EffectPreview();
    static final String EXTRA_AUTOSTART = "autostart";
    /** Set by our Quick Settings tile just before it opens the app: other apps cannot fake an autostart. */
    static volatile String autostartToken;
    private final Handler ui = new Handler(Looper.getMainLooper());
    private final ExecutorService net = Executors.newSingleThreadExecutor();

    private LiveViews.Aurora aurora;
    private LinearLayout deviceChips;
    private final List<View> effectTiles = new ArrayList<>();
    private View hueRow;
    private Ui.Toggle wledSwitch;

    /** ip -> "name|leds" for the devices the user added, in order. */
    private final LinkedHashMap<String, String> devices = new LinkedHashMap<>();
    /** WLEDs found on the network but not added yet: ip -> name. */
    private final LinkedHashMap<String, String> discovered = new LinkedHashMap<>();

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        prefs = getSharedPreferences("settings", MODE_PRIVATE);
        loadTuning();
        loadDevices();
        getWindow().setStatusBarColor(BG);
        getWindow().setNavigationBarColor(BG);

        // ---- pages, built once and switched with a slide
        pageHost = new FrameLayout(this);
        aurora = new LiveViews.Aurora(this);
        pageHost.addView(aurora, new FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT));
        pages.put(PAGE_HOME, buildHome());
        pageHost.addView(pages.get(PAGE_HOME), new FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT));
        miniPlayer = buildMiniPlayer();
        FrameLayout.LayoutParams mlp = new FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(66), Gravity.BOTTOM);
        mlp.leftMargin = mlp.rightMargin = dp(12);
        mlp.bottomMargin = dp(14);
        pageHost.addView(miniPlayer, mlp);
        miniPlayer.setVisibility(View.GONE);

        drawer = new Ui.Drawer(this, pageHost, buildMenu());
        drawer.onSlide = o -> {
            if (menuIcon != null) menuIcon.setMorph(o);
        };
        setContentView(drawer);

        int start = restorePage;
        restorePage = PAGE_HOME;
        if (start != PAGE_HOME) showPage(start, false);
        else if (savedInstanceState == null) Motion.enterStaggered((ViewGroup) ((ScrollView) pages.get(PAGE_HOME)).getChildAt(0), dp(30));
        renderDevices();
        refreshDeviceInfo();
        // first launch: a short welcome that explains how the app works
        if (savedInstanceState == null && !prefs.getBoolean("welcome_seen", false)) {
            Guide.showWelcome(this, () -> prefs.edit().putBoolean("welcome_seen", true).apply());
        }
    }

    // ================================================================ page structure

    static final int PAGE_HOME = 0, PAGE_EFFECTS = 1, PAGE_COLORS = 2, PAGE_DEVICES = 3, PAGE_AUDIO = 4,
            PAGE_CLOCK = 5, PAGE_AUTO = 6, PAGE_ADVANCED = 7;
    private static int restorePage = PAGE_HOME;
    private final Map<Integer, View> pages = new HashMap<>();
    private int currentPage = PAGE_HOME;
    private FrameLayout pageHost;
    private Ui.Drawer drawer;
    private Ui.IconView menuIcon;
    private View miniPlayer;
    private final List<View> menuRows = new ArrayList<>();

    private String pageTitle(int page) {
        switch (page) {
            case PAGE_EFFECTS: return L.t("Effetti", "Effects");
            case PAGE_COLORS: return L.t("Colori e scene", "Colours and scenes");
            case PAGE_DEVICES: return L.t("Dispositivi", "Devices");
            case PAGE_AUDIO: return L.t("Audio e sincronia", "Audio and sync");
            case PAGE_CLOCK: return L.t("Orologio a parole", "Word clock");
            case PAGE_AUTO: return L.t("Drop e automatismi", "Drops and automation");
            case PAGE_ADVANCED: return L.t("Avanzate", "Advanced");
            default: return "LedSync";
        }
    }

    private Ui.Icon pageIcon(int page) {
        switch (page) {
            case PAGE_EFFECTS: return Ui.Icon.SPARK;
            case PAGE_COLORS: return Ui.Icon.PALETTE;
            case PAGE_DEVICES: return Ui.Icon.BULB;
            case PAGE_AUDIO: return Ui.Icon.WAVE;
            case PAGE_CLOCK: return Ui.Icon.CLOCK;
            case PAGE_AUTO: return Ui.Icon.BOLT;
            case PAGE_ADVANCED: return Ui.Icon.TUNE;
            default: return Ui.Icon.HOME;
        }
    }

    /** Switches page: the new one slides in from the side, the old one slides out and fades. */
    private void showPage(int page, boolean animate) {
        if (drawer != null && drawer.isOpen()) drawer.close();
        if (page == currentPage) return;
        View from = pages.get(currentPage);
        View to = pages.get(page);
        if (to == null) {
            to = buildPage(page);
            pages.put(page, to);
            pageHost.addView(to, 1, new FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT));
        }
        boolean forward = page != PAGE_HOME;
        currentPage = page;
        for (int i = 0; i < menuRows.size(); i++) styleMenuRow(menuRows.get(i), (int) menuRows.get(i).getTag() == page);
        to.setVisibility(View.VISIBLE);
        to.bringToFront();
        miniPlayer.bringToFront();
        if (to instanceof ScrollView) ((ScrollView) to).scrollTo(0, 0);
        float d = dp(48) * (forward ? 1 : -1);
        if (animate && Ui.animationsOn()) {
            to.setAlpha(0f);
            to.setTranslationX(d);
            to.animate().alpha(1f).translationX(0).setStartDelay(60).setDuration(380).setInterpolator(Motion.EASE_OUT).start();
            if (from != null) {
                View f = from;
                f.animate().alpha(0f).translationX(-d * 0.5f).setStartDelay(0).setDuration(200).setInterpolator(Motion.EASE_OUT)
                        .withEndAction(() -> { f.setVisibility(View.GONE); f.setTranslationX(0); f.setAlpha(1f); }).start();
            }
        } else {
            to.setAlpha(1f);
            to.setTranslationX(0);
            if (from != null) from.setVisibility(View.GONE);
        }
        showMiniPlayer(page != PAGE_HOME, animate);
    }

    @Override
    public void onBackPressed() {
        if (drawer != null && drawer.isOpen()) drawer.close();
        else if (currentPage != PAGE_HOME) showPage(PAGE_HOME, true);
        else super.onBackPressed();
    }

    private View buildPage(int page) {
        LinearLayout col = pageColumn();
        col.addView(topBar(pageTitle(page), false, null), matchWrap());
        switch (page) {
            case PAGE_EFFECTS: buildEffectsPage(col); break;
            case PAGE_COLORS: buildColorsPage(col); break;
            case PAGE_DEVICES: buildDevicesPage(col); break;
            case PAGE_AUDIO: buildAudioPage(col); break;
            case PAGE_CLOCK: buildClockPage(col); break;
            case PAGE_AUTO: buildAutoPage(col); break;
            case PAGE_ADVANCED: buildAdvancedPage(col); break;
            default: break;
        }
        View bottom = new View(this);
        col.addView(bottom, new LinearLayout.LayoutParams(1, dp(100))); // room for the mini player
        return wrapScroll(col);
    }

    private LinearLayout pageColumn() {
        LinearLayout col = new LinearLayout(this);
        col.setOrientation(LinearLayout.VERTICAL);
        col.setPadding(0, dp(8), 0, dp(24));
        return col;
    }

    private ScrollView wrapScroll(LinearLayout col) {
        ScrollView sv = new ScrollView(this);
        sv.setVerticalScrollBarEnabled(false);
        sv.setOverScrollMode(View.OVER_SCROLL_IF_CONTENT_SCROLLS);
        sv.addView(col);
        sv.setOnScrollChangeListener((v, x, y, ox, oy) -> aurora.setScroll(y));
        return sv;
    }

    /** Page header: menu or back button, title, and an optional button on the right. */
    private LinearLayout topBar(String title, boolean home, View right) {
        LinearLayout bar = row();
        bar.setGravity(Gravity.CENTER_VERTICAL);
        bar.setPadding(dp(14), dp(10), dp(14), dp(10));
        Ui.IconView ic = new Ui.IconView(this, home ? Ui.Icon.MENU : Ui.Icon.BACK, TEXT);
        ic.setPadding(dp(10), dp(10), dp(10), dp(10));
        GradientDrawable b = new GradientDrawable();
        b.setColor(0xCC13151E);
        b.setCornerRadius(dp(15));
        ic.setBackground(Motion.ripple(b));
        ic.setContentDescription(home ? L.t("Menu", "Menu") : L.t("Indietro", "Back"));
        ic.setOnClickListener(v -> { if (home) drawer.openMenu(); else showPage(PAGE_HOME, true); });
        Motion.press(ic);
        if (home) menuIcon = ic;
        bar.addView(ic, new LinearLayout.LayoutParams(dp(44), dp(44)));
        View t;
        if (home) {
            // just the name, quiet: the lights and the stage are what should catch the eye
            t = text(title, 19, TEXT, false);
            ((TextView) t).setTypeface(Typeface.create("sans-serif-medium", Typeface.NORMAL));
            ((TextView) t).setLetterSpacing(0.02f);
        } else {
            t = text(title, 22, TEXT, true);
            ((TextView) t).setTypeface(Typeface.create("sans-serif-black", Typeface.NORMAL));
        }
        t.setPadding(dp(14), 0, 0, 0);
        bar.addView(t, weight());
        if (right != null) bar.addView(right);
        return bar;
    }

    /** Small grey caption above a group of settings. */
    private TextView cap(String s) {
        TextView t = text(s.toUpperCase(), 12, 0xFF6B7189, true);
        t.setLetterSpacing(0.1f);
        t.setPadding(dp(24), dp(20), dp(24), dp(8));
        return t;
    }

    /** A rounded group that holds rows of settings. */
    private LinearLayout group() {
        LinearLayout g = new LinearLayout(this);
        g.setOrientation(LinearLayout.VERTICAL);
        g.setPadding(dp(16), dp(6), dp(16), dp(10));
        GradientDrawable d = new GradientDrawable();
        d.setColor(0xE613151E);
        d.setCornerRadius(dp(22));
        d.setStroke(dp(1), 0x0FFFFFFF);
        g.setBackground(d);
        Motion.animateLayout(g);
        return g;
    }

    private LinearLayout.LayoutParams groupParams() {
        LinearLayout.LayoutParams lp = matchWrap();
        lp.leftMargin = lp.rightMargin = dp(16);
        return lp;
    }

    private TextView hint(String s) {
        TextView t = text(s, 12.5f, TEXT_2, false);
        t.setLineSpacing(0, 1.15f);
        t.setPadding(dp(24), dp(8), dp(24), 0);
        return t;
    }

    // ================================================================ home

    private TextView stageName, stageSub, stageLabel, countChip;
    private View stageDot, dropChip;
    private EffectPreview.Strip stageStrip;
    private Ui.PlayButton homePlay, miniPlay;
    private TextView miniName, miniSub;
    private LinearLayout fxRail;
    private final List<Ui.Orb> orbs = new ArrayList<>();
    private final List<TextView> orbLabels = new ArrayList<>();
    private TextView sourceChip, beatChip, autoChip;

    private View buildHome() {
        LinearLayout col = pageColumn();
        // header: menu, name, lights chip
        countChip = chip("", null);
        countChip.setOnClickListener(v -> showPage(PAGE_DEVICES, true));
        LinearLayout cc = row();
        cc.setGravity(Gravity.CENTER_VERTICAL);
        stageDot = new View(this);
        GradientDrawable dd = new GradientDrawable();
        dd.setShape(GradientDrawable.OVAL);
        dd.setColor(0xFF34D399);
        stageDot.setBackground(dd);
        // room around the dot: it grows by half while it breathes and must not be cut
        LinearLayout.LayoutParams dlp = new LinearLayout.LayoutParams(dp(8), dp(8));
        dlp.setMargins(dp(4), dp(4), dp(2), dp(4));
        cc.addView(stageDot, dlp);
        cc.setClipChildren(false);
        cc.setClipToPadding(false);
        cc.addView(countChip);
        LinearLayout ccWrap = row();
        ccWrap.setGravity(Gravity.CENTER_VERTICAL);
        ccWrap.setPadding(dp(8), 0, 0, 0);
        ccWrap.setClipChildren(false);
        GradientDrawable ccb = new GradientDrawable();
        ccb.setColor(0xCC13151E);
        ccb.setCornerRadius(dp(20));
        ccWrap.setBackground(Motion.ripple(ccb));
        ccWrap.addView(cc);
        ccWrap.setOnClickListener(v -> showPage(PAGE_DEVICES, true));
        Motion.press(ccWrap);
        countChip.setBackground(null);
        countChip.setClickable(false);
        col.addView(topBar("LedSync", true, ccWrap), matchWrap());

        // stage: the playing effect, big, with its lights
        LinearLayout stage = new LinearLayout(this);
        stage.setOrientation(LinearLayout.VERTICAL);
        stage.setPadding(dp(24), dp(18), dp(24), 0);
        LinearLayout lr = row();
        lr.setGravity(Gravity.CENTER_VERTICAL);
        stageLabel = text("", 12, 0xB3FFFFFF, true);
        stageLabel.setLetterSpacing(0.14f);
        lr.addView(stageLabel, weight());
        dropChip = chip(L.t("⚡ Drop", "⚡ Drop"), v -> {
            Tuning.dropEffects = !Tuning.dropEffects;
            saveBool("drop_fx", Tuning.dropEffects);
            updateHomeChips();
        });
        lr.addView(dropChip);
        stage.addView(lr, matchWrap());
        stageName = text("", 36, TEXT, true);
        stageName.setTypeface(Typeface.create("sans-serif-black", Typeface.NORMAL));
        stageName.setLetterSpacing(-0.02f);
        stageName.setSingleLine(true);
        stageName.setEllipsize(android.text.TextUtils.TruncateAt.END);
        stage.addView(stageName);
        stageSub = text("", 14, 0xC0FFFFFF, false);
        stageSub.setSingleLine(true);
        stageSub.setEllipsize(android.text.TextUtils.TruncateAt.END);
        stage.addView(stageSub);
        stageStrip = preview.strip(this, Tuning.directEffect, 44, true);
        stageStrip.setOnClickListener(v -> nextEffect());
        LinearLayout.LayoutParams sp = new LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(70));
        sp.topMargin = dp(18);
        stage.addView(stageStrip, sp);
        col.addView(stage, matchWrap());

        // play + brightness
        LinearLayout ctl = row();
        ctl.setGravity(Gravity.CENTER_VERTICAL);
        ctl.setPadding(dp(16), dp(10), dp(20), 0);
        homePlay = new Ui.PlayButton(this);
        homePlay.setContentDescription(L.t("Avvia o ferma", "Start or stop"));
        homePlay.setOnClickListener(v -> { Ui.tap(v); onToggle(); });
        Motion.press(homePlay);
        ctl.addView(homePlay, new LinearLayout.LayoutParams(dp(76), dp(76)));
        Ui.IconView sun = new Ui.IconView(this, Ui.Icon.SUN, TEXT_2);
        LinearLayout.LayoutParams sunp = new LinearLayout.LayoutParams(dp(22), dp(22));
        sunp.leftMargin = dp(8);
        ctl.addView(sun, sunp);
        Ui.Slider bri = new Ui.Slider(this, 1, 100, (int) Math.round(Tuning.brightness * 100));
        bri.format = v -> v + "%";
        TextView briVal = text(bri.getValue() + "%", 13, TEXT_2, true);
        briVal.setGravity(Gravity.END);
        bri.listener = (v, user) -> {
            briVal.setText(v + "%");
            if (!user) return;
            Tuning.brightness = v / 100.0;
            syncControls();
            save("app_bri", v);
            if (!Tuning.directMode) sendWledDebounced("{\"on\":true,\"bri\":" + Math.round(v * 2.55) + "}");
        };
        brightnessSliders.add(bri);
        ctl.addView(bri, weight());
        ctl.addView(briVal, new LinearLayout.LayoutParams(dp(42), ViewGroup.LayoutParams.WRAP_CONTENT));
        col.addView(ctl, matchWrap());

        // quick switches
        HorizontalScrollView qs = new HorizontalScrollView(this);
        qs.setHorizontalScrollBarEnabled(false);
        qs.setClipToPadding(false);
        qs.setPadding(dp(20), dp(12), dp(20), 0);
        LinearLayout q = row();
        sourceChip = chip("", v -> {
            Tuning.micMode = !Tuning.micMode;
            saveBool("mic_mode", Tuning.micMode);
            if (CaptureService.running) toast(L.t("Ferma e riavvia per cambiare sorgente", "Stop and start again to change the source"));
            updateHomeChips();
        });
        beatChip = chip(L.t("Colori a tempo", "Colours on the beat"), v -> {
            Tuning.beatColors = !Tuning.beatColors;
            saveBool("beat_colors", Tuning.beatColors);
            updateHomeChips();
            if (Tuning.beatColors && !DirectEffects.followsBeatColors(Tuning.directEffect))
                toast(DirectEffects.NAMES[Tuning.directEffect] + L.t(" ha colori suoi: prova un altro effetto", " has its own colours: try another effect"));
        });
        autoChip = chip("", v -> {
            int[] opts = {0, 15, 30, 60};
            int at = 0;
            for (int i = 0; i < opts.length; i++) if (opts[i] == Tuning.autoCycleSec) at = i;
            Tuning.autoCycleSec = opts[(at + 1) % opts.length];
            save("auto_cycle", Tuning.autoCycleSec);
            updateHomeChips();
        });
        for (TextView c : new TextView[]{sourceChip, beatChip, autoChip}) {
            LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT);
            lp.rightMargin = dp(8);
            q.addView(c, lp);
        }
        qs.addView(q);
        col.addView(qs, matchWrap());

        // effects rail
        col.addView(sectionHead(L.t("Effetti", "Effects"), L.t("Tutti ", "All ") + DirectEffects.NAMES.length + " ›", v -> showPage(PAGE_EFFECTS, true)), matchWrap());
        HorizontalScrollView fs = new HorizontalScrollView(this);
        fs.setHorizontalScrollBarEnabled(false);
        fs.setClipToPadding(false);
        fs.setPadding(dp(16), 0, dp(16), 0);
        fxRail = row();
        fs.addView(fxRail);
        col.addView(fs, matchWrap());
        renderFxRail();

        // colours
        col.addView(sectionHead(L.t("Colori", "Colours"), L.t("Altro ›", "More ›"), v -> showPage(PAGE_COLORS, true)), matchWrap());
        HorizontalScrollView cs = new HorizontalScrollView(this);
        cs.setHorizontalScrollBarEnabled(false);
        cs.setClipToPadding(false);
        cs.setPadding(dp(14), 0, dp(14), 0);
        cs.addView(orbRow());
        col.addView(cs, matchWrap());

        // scenes (favourites)
        col.addView(sectionHead(L.t("Scene", "Scenes"), null, null), matchWrap());
        HorizontalScrollView favScroll = new HorizontalScrollView(this);
        favScroll.setHorizontalScrollBarEnabled(false);
        favScroll.setClipToPadding(false);
        favScroll.setPadding(dp(20), 0, dp(20), 0);
        favRow = row();
        favScroll.addView(favRow);
        col.addView(favScroll, matchWrap());
        renderFavourites();

        updateHomeChips();
        updateStage(false);
        return wrapScroll(col);
    }

    private final List<Ui.Slider> brightnessSliders = new ArrayList<>();

    private LinearLayout sectionHead(String title, String more, View.OnClickListener click) {
        LinearLayout r = row();
        r.setGravity(Gravity.CENTER_VERTICAL);
        r.setPadding(dp(22), dp(24), dp(22), dp(10));
        r.addView(text(title, 16, TEXT, true), weight());
        if (more != null) {
            TextView m = text(more, 13, TEXT_2, true);
            m.setPadding(dp(8), dp(4), 0, dp(4));
            m.setOnClickListener(click);
            Motion.press(m);
            r.addView(m);
        }
        return r;
    }

    /** A rounded chip; switch chips light up in violet when on. */
    private TextView chip(String label, View.OnClickListener click) {
        TextView c = text(label, 13.5f, TEXT, true);
        c.setGravity(Gravity.CENTER_VERTICAL);
        c.setPadding(dp(14), dp(9), dp(14), dp(9));
        c.setSingleLine(true);
        styleChip(c, false);
        if (click != null) {
            c.setOnClickListener(v -> { Ui.tap(v); click.onClick(v); Motion.pop(v); });
            Motion.press(c);
        }
        return c;
    }

    private void styleChip(TextView c, boolean on) {
        GradientDrawable d = on
                ? new GradientDrawable(GradientDrawable.Orientation.LEFT_RIGHT, new int[]{0x668B5CF6, 0x55EC4899})
                : new GradientDrawable();
        if (!on) d.setColor(0xCC1B1E2A);
        d.setCornerRadius(dp(20));
        if (on) d.setStroke(dp(1), 0x66C4B5FD);
        c.setBackground(Motion.ripple(d));
        c.setTextColor(on ? 0xFFFFFFFF : TEXT);
    }

    private Ui.Toggle beatToggle, dropToggle;
    private Ui.Segmented srcSeg, cycleSeg;

    /** The same setting can be on the home page and on another page: keep them all showing the same thing. */
    private void syncControls() {
        int b = (int) Math.round(Tuning.brightness * 100);
        for (Ui.Slider s : brightnessSliders) if (s.getValue() != b) s.setValue(b);
        if (beatToggle != null) beatToggle.setChecked(Tuning.beatColors);
        if (dropToggle != null) dropToggle.setChecked(Tuning.dropEffects);
        if (srcSeg != null) srcSeg.select(Tuning.micMode ? 1 : 0, false);
        if (cycleSeg != null) {
            int[] cyc = {0, 15, 30, 60};
            for (int i = 0; i < cyc.length; i++) if (cyc[i] == Tuning.autoCycleSec) cycleSeg.select(i, false);
        }
        updateBeatHint();
    }

    /** Some effects have fixed colours (fire, lava…): say so under "Colours on the beat". */
    private void updateBeatHint() {
        if (beatToggle == null) return;
        TextView sub = (TextView) ((LinearLayout) ((LinearLayout) beatToggle.getParent()).getChildAt(0)).getChildAt(1);
        boolean works = DirectEffects.followsBeatColors(Tuning.directEffect);
        sub.setText(works ? L.t("I colori avanzano a ogni battito", "Colours step forward on every beat")
                : L.t("Non vale per ", "Does not apply to ") + DirectEffects.NAMES[Tuning.directEffect] + L.t(", che ha colori suoi", ", which has its own colours"));
        sub.setTextColor(works ? TEXT_2 : 0xFFFBBF24);
    }

    private void updateHomeChips() {
        syncControls();
        if (sourceChip == null) return;
        sourceChip.setText(Tuning.micMode ? L.t("Microfono", "Microphone") : L.t("Audio del telefono", "Phone audio"));
        styleChip(sourceChip, true);
        styleChip(beatChip, Tuning.beatColors);
        autoChip.setText(Tuning.autoCycleSec == 0 ? L.t("↻  Cambio auto", "↻  Auto change") : L.t("↻  Cambio ogni ", "↻  Change every ") + Tuning.autoCycleSec + " s");
        styleChip(autoChip, Tuning.autoCycleSec != 0);
        if (dropChip != null) {
            styleChip((TextView) dropChip, Tuning.dropEffects);
            ((TextView) dropChip).setText(Tuning.dropEffects ? "⚡ Drop" : L.t("⚡ Drop spento", "⚡ Drop off"));
        }
    }

    /** Effect cards on the home page: the main ones, plus the playing one if it is not among them. */
    private void renderFxRail() {
        fxRail.removeAllViews();
        List<Integer> list = new ArrayList<>();
        boolean in = false;
        for (int m : DirectEffects.MAIN_EFFECTS) { list.add(m); if (m == Tuning.directEffect) in = true; }
        if (!in) list.add(0, Tuning.directEffect);
        List<View> old = new ArrayList<>(effectTiles);
        for (View t : old) if (t.getParent() == fxRail || t.getParent() == null) effectTiles.remove(t);
        for (int idx : list) {
            LinearLayout card = new LinearLayout(this);
            card.setOrientation(LinearLayout.VERTICAL);
            card.setPadding(dp(14), dp(12), dp(14), dp(14));
            TextView n = text(DirectEffects.NAMES[idx], 14, TEXT, true);
            n.setSingleLine(true);
            n.setEllipsize(android.text.TextUtils.TruncateAt.END);
            card.addView(n);
            LinearLayout.LayoutParams plp = new LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(7));
            plp.topMargin = dp(12);
            card.addView(preview.strip(this, idx), plp);
            card.setTag(idx);
            card.setOnClickListener(v -> { Ui.tap(v); selectEffect(idx); });
            Motion.press(card);
            effectTiles.add(card);
            LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(dp(124), ViewGroup.LayoutParams.WRAP_CONTENT);
            lp.rightMargin = dp(10);
            fxRail.addView(card, lp);
        }
        updateEffectTiles();
    }

    private LinearLayout orbRow() {
        LinearLayout r = row();
        for (int g = 0; g < DirectEffects.GRADIENT_NAMES.length; g++) {
            int idx = g;
            LinearLayout c = new LinearLayout(this);
            c.setOrientation(LinearLayout.VERTICAL);
            c.setGravity(Gravity.CENTER_HORIZONTAL);
            Ui.Orb orb = new Ui.Orb(this, DirectEffects.GRADIENTS[g], g == Tuning.gradient);
            orb.setTag(g);
            orb.setContentDescription(DirectEffects.GRADIENT_NAMES[g]);
            orb.setOnClickListener(v -> { Ui.tap(v); selectGradient(idx); });
            Motion.press(orb);
            orbs.add(orb);
            c.addView(orb, new LinearLayout.LayoutParams(dp(62), dp(62)));
            TextView l = text(DirectEffects.GRADIENT_NAMES[g], 11.5f, g == Tuning.gradient ? TEXT : TEXT_2, true);
            l.setSingleLine(true);
            orbLabels.add(l);
            l.setTag(g);
            c.addView(l);
            LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(dp(72), ViewGroup.LayoutParams.WRAP_CONTENT);
            r.addView(c, lp);
        }
        return r;
    }

    private void selectGradient(int g) {
        Tuning.gradient = g;
        save("d_gradient", g);
        if (Tuning.directEffect == DirectEffects.PULSE) {
            // the gradient only shows on gradient effects; on Bass pulse the hue is used
            toast(L.t("Pulsazione bassi usa il suo colore (Colori e scene)", "Bass pulse uses its own colour (Colours and scenes)"));
        }
        updateGradientChips();
        updateEffectTiles();
        updateStage(true);
    }

    /** The big "now playing" block: name slides when the effect changes. */
    private int stageShownEffect = -1;

    private void updateStage(boolean animate) {
        if (stageName == null) return;
        int fx = Tuning.directEffect;
        String name = Tuning.directMode ? DirectEffects.NAMES[fx] : L.t("Effetti di WLED", "WLED effects");
        stageStrip.effect = fx;
        if (miniName != null) miniName.setText(name);
        if (fx != stageShownEffect && animate && Ui.animationsOn() && stageShownEffect >= 0) {
            stageName.animate().cancel();
            stageName.animate().alpha(0f).translationY(-dp(14)).setDuration(140).withEndAction(() -> {
                stageName.setText(name);
                stageName.setTranslationY(dp(18));
                stageName.animate().alpha(1f).translationY(0).setDuration(420).setInterpolator(Ui.SPRING).start();
            }).start();
        } else {
            stageName.setText(name);
        }
        stageShownEffect = fx;
    }

    private void nextEffect() {
        int[] order = DirectEffects.MAIN_EFFECTS;
        int at = -1;
        for (int i = 0; i < order.length; i++) if (order[i] == Tuning.directEffect) at = i;
        selectEffect(order[(at + 1) % order.length]);
    }

    // ================================================================ mini player

    private View buildMiniPlayer() {
        LinearLayout m = row();
        m.setGravity(Gravity.CENTER_VERTICAL);
        m.setPadding(dp(6), 0, dp(10), 0);
        GradientDrawable d = new GradientDrawable();
        d.setColor(0xF21B1E2A);
        d.setCornerRadius(dp(24));
        d.setStroke(dp(1), 0x1AFFFFFF);
        m.setBackground(d);
        m.setElevation(dp(12));
        miniPlay = new Ui.PlayButton(this);
        miniPlay.setOnClickListener(v -> { Ui.tap(v); onToggle(); });
        Motion.press(miniPlay);
        m.addView(miniPlay, new LinearLayout.LayoutParams(dp(56), dp(56)));
        LinearLayout t = new LinearLayout(this);
        t.setOrientation(LinearLayout.VERTICAL);
        t.setPadding(dp(8), 0, 0, 0);
        miniName = text(DirectEffects.NAMES[Tuning.directEffect], 15, TEXT, true);
        miniName.setSingleLine(true);
        miniSub = text("", 12, TEXT_2, false);
        miniSub.setSingleLine(true);
        miniSub.setEllipsize(android.text.TextUtils.TruncateAt.END);
        t.addView(miniName);
        t.addView(miniSub);
        m.addView(t, weight());
        t.setOnClickListener(v -> showPage(PAGE_HOME, true));
        Ui.IconView next = new Ui.IconView(this, Ui.Icon.NEXT, TEXT);
        next.setPadding(dp(12), dp(12), dp(12), dp(12));
        next.setContentDescription(L.t("Effetto successivo", "Next effect"));
        next.setOnClickListener(v -> { Ui.tap(v); nextEffect(); Motion.pop(miniName); });
        Motion.press(next);
        m.addView(next, new LinearLayout.LayoutParams(dp(46), dp(46)));
        return m;
    }

    private void showMiniPlayer(boolean show, boolean animate) {
        if (show == (miniPlayer.getVisibility() == View.VISIBLE) && miniPlayer.getTranslationY() == 0) {
            if (show) return;
        }
        miniPlayer.animate().cancel();
        if (!animate || !Ui.animationsOn()) {
            miniPlayer.setVisibility(show ? View.VISIBLE : View.GONE);
            miniPlayer.setTranslationY(0);
            return;
        }
        if (show) {
            miniPlayer.setVisibility(View.VISIBLE);
            miniPlayer.setTranslationY(dp(110));
            miniPlayer.animate().translationY(0).setStartDelay(120).setDuration(520).setInterpolator(Ui.SOFT).start();
        } else {
            miniPlayer.animate().translationY(dp(110)).setStartDelay(0).setDuration(260).setInterpolator(Motion.EASE_OUT)
                    .withEndAction(() -> miniPlayer.setVisibility(View.GONE)).start();
        }
    }

    // ================================================================ side menu

    private ViewGroup buildMenu() {
        LinearLayout m = new LinearLayout(this);
        m.setOrientation(LinearLayout.VERTICAL);
        m.setPadding(dp(12), dp(28), dp(12), dp(20));
        GradientDrawable bg = new GradientDrawable();
        bg.setColor(0xFF10121A);
        bg.setCornerRadii(new float[]{0, 0, dp(30), dp(30), dp(30), dp(30), 0, 0});
        m.setBackground(bg);
        m.setElevation(dp(24));
        m.setClickable(true);

        LinearLayout head = row();
        head.setGravity(Gravity.CENTER_VERTICAL);
        head.setPadding(dp(10), 0, 0, dp(18));
        android.widget.ImageView logo = new android.widget.ImageView(this);
        logo.setImageResource(R.mipmap.ic_launcher);
        head.addView(logo, new LinearLayout.LayoutParams(dp(48), dp(48)));
        LinearLayout ht = new LinearLayout(this);
        ht.setOrientation(LinearLayout.VERTICAL);
        ht.setPadding(dp(12), 0, 0, 0);
        ht.addView(text("LedSync", 19, TEXT, true));
        ht.addView(text(L.t("Le tue luci a tempo di musica", "Your lights in time with the music"), 12, TEXT_2, false));
        head.addView(ht, weight());
        m.addView(head, matchWrap());

        int[][] groups = {{PAGE_HOME, PAGE_EFFECTS, PAGE_COLORS, PAGE_DEVICES}, {PAGE_AUDIO, PAGE_CLOCK, PAGE_AUTO, PAGE_ADVANCED}};
        for (int[] g : groups) {
            for (int p : g) m.addView(menuRow(pageIcon(p), p == PAGE_HOME ? "Home" : pageTitle(p), p, v -> showPage(p, true)), matchWrap());
            View hr = new View(this);
            hr.setBackgroundColor(0x12FFFFFF);
            LinearLayout.LayoutParams hp = new LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(1));
            hp.setMargins(dp(14), dp(8), dp(14), dp(8));
            m.addView(hr, hp);
        }
        m.addView(menuRow(Ui.Icon.HELP, L.t("Guida", "Guide"), -1, v -> { drawer.close(); Guide.showGuide(this); }), matchWrap());
        m.addView(menuRow(Ui.Icon.GLOBE, L.t("Lingua", "Language") + "  ·  " + (L.IT ? "Italiano" : "English"), -1,
                v -> { drawer.close(); chooseLanguage(); }), matchWrap());
        return m;
    }

    private View menuRow(Ui.Icon icon, String label, int page, View.OnClickListener click) {
        LinearLayout r = row();
        r.setGravity(Gravity.CENTER_VERTICAL);
        r.setPadding(dp(14), dp(11), dp(14), dp(11));
        Ui.IconView ic = new Ui.IconView(this, icon, TEXT_2);
        r.addView(ic, new LinearLayout.LayoutParams(dp(22), dp(22)));
        TextView t = text(label, 15, TEXT, true);
        t.setPadding(dp(16), 0, 0, 0);
        r.addView(t, weight());
        r.setTag(page);
        r.setOnClickListener(v -> { Ui.tap(v); click.onClick(v); });
        Motion.press(r);
        if (page >= 0) menuRows.add(r);
        styleMenuRow(r, page == currentPage);
        return r;
    }

    private void styleMenuRow(View r, boolean sel) {
        GradientDrawable d = sel
                ? new GradientDrawable(GradientDrawable.Orientation.LEFT_RIGHT, new int[]{0x448B5CF6, 0x22EC4899})
                : new GradientDrawable();
        if (!sel) d.setColor(0x00000000);
        d.setCornerRadius(dp(16));
        r.setBackground(Motion.ripple(d));
        ((Ui.IconView) ((LinearLayout) r).getChildAt(0)).setColor(sel ? 0xFFD8C8FF : TEXT_2);
    }

    // ================================================================ other pages

    private void buildEffectsPage(LinearLayout col) {
        String[] cats = new String[DirectEffects.CATEGORY_NAMES.length + 1];
        cats[0] = L.t("Tutti", "All");
        System.arraycopy(DirectEffects.CATEGORY_NAMES, 0, cats, 1, DirectEffects.CATEGORY_NAMES.length);
        HorizontalScrollView hs = new HorizontalScrollView(this);
        hs.setHorizontalScrollBarEnabled(false);
        hs.setClipToPadding(false);
        hs.setPadding(dp(16), dp(4), dp(16), dp(6));
        LinearLayout fr = row();
        hs.addView(fr);
        col.addView(hs, matchWrap());
        LinearLayout list = new LinearLayout(this);
        list.setOrientation(LinearLayout.VERTICAL);
        list.setPadding(dp(12), 0, dp(12), 0);
        col.addView(list, matchWrap());
        List<TextView> filters = new ArrayList<>();
        int[] chosen = {0};
        Runnable[] fill = new Runnable[1];
        for (int i = 0; i < cats.length; i++) {
            int k = i;
            TextView c = chip(cats[i], v -> { chosen[0] = k; fill[0].run(); });
            filters.add(c);
            LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT);
            lp.rightMargin = dp(8);
            fr.addView(c, lp);
        }
        List<View> rows = new ArrayList<>();
        fill[0] = () -> {
            for (int i = 0; i < filters.size(); i++) styleChip(filters.get(i), i == chosen[0]);
            effectTiles.removeAll(rows);
            List<View> strips = new ArrayList<>();
            for (View r : rows) strips.add(((LinearLayout) ((LinearLayout) r).getChildAt(0)).getChildAt(2));
            preview.remove(strips);
            rows.clear();
            list.removeAllViews();
            for (int c = 0; c < DirectEffects.CATEGORIES.length; c++) {
                if (chosen[0] != 0 && chosen[0] != c + 1) continue;
                TextView h = cap(DirectEffects.CATEGORY_NAMES[c]);
                h.setPadding(dp(12), dp(16), dp(12), dp(4));
                list.addView(h);
                for (int idx : DirectEffects.CATEGORIES[c]) {
                    View r = effectRow(idx);
                    rows.add(r);
                    list.addView(r, matchWrap());
                }
            }
            updateEffectTiles();
            if (Ui.animationsOn()) {
                for (int i = 0; i < list.getChildCount() && i < 12; i++) {
                    View v = list.getChildAt(i);
                    v.setAlpha(0f);
                    v.setTranslationY(dp(14));
                    v.animate().alpha(1f).translationY(0).setStartDelay(25L * i).setDuration(320).setInterpolator(Motion.EASE_OUT).start();
                }
            }
        };
        fill[0].run();
    }

    private View effectRow(int idx) {
        LinearLayout r = row();
        r.setGravity(Gravity.CENTER_VERTICAL);
        r.setPadding(dp(14), dp(12), dp(14), dp(14));
        LinearLayout t = new LinearLayout(this);
        t.setOrientation(LinearLayout.VERTICAL);
        t.addView(text(DirectEffects.NAMES[idx], 15, TEXT, true));
        t.addView(text(DirectEffects.DESCRIPTIONS[idx], 12.5f, TEXT_2, false));
        LinearLayout.LayoutParams plp = new LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(6));
        plp.topMargin = dp(10);
        t.addView(preview.strip(this, idx), plp);
        r.addView(t, weight());
        r.setTag(idx);
        r.setOnClickListener(v -> { Ui.tap(v); selectEffect(idx); });
        Motion.press(r);
        effectTiles.add(r);
        LinearLayout.LayoutParams lp = matchWrap();
        lp.bottomMargin = dp(4);
        r.setLayoutParams(lp);
        return r;
    }

    private void buildColorsPage(LinearLayout col) {
        col.addView(cap(L.t("Colori", "Colours")));
        LinearLayout grid = new LinearLayout(this);
        grid.setOrientation(LinearLayout.VERTICAL);
        grid.setPadding(dp(10), 0, dp(10), 0);
        // the same orbs as on the home page, four per row
        LinearLayout all = orbRow();
        List<View> cells = new ArrayList<>();
        while (all.getChildCount() > 0) { View v = all.getChildAt(0); all.removeViewAt(0); cells.add(v); }
        for (int i = 0; i < cells.size(); i += 4) {
            LinearLayout r = row();
            for (int k = i; k < i + 4; k++) {
                if (k < cells.size()) r.addView(cells.get(k), weight());
                else r.addView(new View(this), weight());
            }
            LinearLayout.LayoutParams lp = matchWrap();
            lp.bottomMargin = dp(10);
            grid.addView(r, lp);
        }
        col.addView(grid, matchWrap());
        LinearLayout g = group();
        LinearLayout hueBox = new LinearLayout(this);
        hueBox.setOrientation(LinearLayout.VERTICAL);
        slider(hueBox, L.t("Colore della pulsazione", "Pulse colour"), 0, 359, Tuning.hue, v -> v + "°",
                v -> { Tuning.hue = v; save("d_hue", v); });
        hueRow = hueBox;
        g.addView(hueBox, matchWrap());
        Ui.Slider bri = slider(g, L.t("Luminosità", "Brightness"), 1, 100, (int) Math.round(Tuning.brightness * 100), v -> v + "%", v -> {
            Tuning.brightness = v / 100.0;
            syncControls();
            save("app_bri", v);
            if (!Tuning.directMode) sendWledDebounced("{\"on\":true,\"bri\":" + Math.round(v * 2.55) + "}");
        });
        brightnessSliders.add(bri);
        beatToggle = toggleRow(g, L.t("Colori a tempo", "Colours on the beat"), L.t("I colori avanzano a ogni battito", "Colours step forward on every beat"), Tuning.beatColors,
                on -> { Tuning.beatColors = on; saveBool("beat_colors", on); updateHomeChips(); });
        col.addView(g, groupParams());
        updateHueVisibility();

        col.addView(cap(L.t("Scene salvate", "Saved scenes")));
        col.addView(hint(L.t("Una scena ricorda effetto, colori e forma. Tieni premuto per cancellarla.", "A scene remembers effect, colours and shape. Long-press to delete it.")));
        HorizontalScrollView fs = new HorizontalScrollView(this);
        fs.setHorizontalScrollBarEnabled(false);
        fs.setClipToPadding(false);
        fs.setPadding(dp(20), dp(10), dp(20), 0);
        favRow2 = row();
        fs.addView(favRow2);
        col.addView(fs, matchWrap());
        renderFavourites();
    }

    private LinearLayout favRow2;

    private void buildDevicesPage(LinearLayout col) {
        Ui.IconView diag = new Ui.IconView(this, Ui.Icon.GAUGE, TEXT);
        diag.setPadding(dp(10), dp(10), dp(10), dp(10));
        GradientDrawable b = new GradientDrawable();
        b.setColor(0xCC13151E);
        b.setCornerRadius(dp(15));
        diag.setBackground(Motion.ripple(b));
        diag.setContentDescription(L.t("Diagnostica", "Diagnostics"));
        diag.setOnClickListener(v -> showDiagnostics());
        Motion.press(diag);
        ((LinearLayout) col.getChildAt(0)).addView(diag, new LinearLayout.LayoutParams(dp(44), dp(44)));

        col.addView(cap(L.t("Le tue luci", "Your lights")));
        LinearLayout g = group();
        g.setPadding(dp(8), dp(8), dp(8), dp(8));
        deviceChips = new LinearLayout(this);
        deviceChips.setOrientation(LinearLayout.VERTICAL);
        Motion.animateLayout(deviceChips);
        g.addView(deviceChips, matchWrap());
        col.addView(g, groupParams());

        col.addView(cap(L.t("Aggiungi e collega", "Add and connect")));
        LinearLayout g2 = group();
        g2.setPadding(dp(8), dp(6), dp(8), dp(6));
        g2.addView(actionRow(Ui.Icon.SEARCH, L.t("Cerca in rete", "Search network"), L.t("Trova WLED, Yeelight, Govee e Hue", "Finds WLED, Yeelight, Govee and Hue"), v -> discover()), matchWrap());
        g2.addView(actionRow(Ui.Icon.PLUS, L.t("Aggiungi con l'IP", "Add by IP"), L.t("Se la ricerca non la trova", "If the search does not find it"), v -> askIp()), matchWrap());
        g2.addView(actionRow(Ui.Icon.CHAIN, L.t("Striscia unica", "Joined strip"), L.t("L'effetto passa da una luce all'altra", "The effect runs across several lights"), v -> editChain()), matchWrap());
        g2.addView(actionRow(Ui.Icon.GAUGE, L.t("Diagnostica connessione e ritardi", "Connection and latency check"), L.t("Ping e fotogrammi persi", "Ping and dropped frames"), v -> showDiagnostics()), matchWrap());
        col.addView(g2, groupParams());
        renderDevices();
    }

    private View actionRow(Ui.Icon icon, String title, String sub, View.OnClickListener click) {
        LinearLayout r = row();
        r.setGravity(Gravity.CENTER_VERTICAL);
        r.setPadding(dp(10), dp(10), dp(10), dp(10));
        Ui.IconView ic = new Ui.IconView(this, icon, 0xFFCBB6FF);
        ic.setPadding(dp(9), dp(9), dp(9), dp(9));
        GradientDrawable ib = new GradientDrawable();
        ib.setColor(0x2A8B5CF6);
        ib.setCornerRadius(dp(13));
        ic.setBackground(ib);
        r.addView(ic, new LinearLayout.LayoutParams(dp(40), dp(40)));
        LinearLayout t = new LinearLayout(this);
        t.setOrientation(LinearLayout.VERTICAL);
        t.setPadding(dp(14), 0, 0, 0);
        t.addView(text(title, 15, TEXT, true));
        t.addView(text(sub, 12, TEXT_2, false));
        r.addView(t, weight());
        GradientDrawable d = new GradientDrawable();
        d.setColor(0x00000000);
        d.setCornerRadius(dp(16));
        r.setBackground(Motion.ripple(d));
        r.setOnClickListener(v -> { Ui.tap(v); click.onClick(v); });
        Motion.press(r);
        return r;
    }

    private void buildAudioPage(LinearLayout col) {
        col.addView(cap(L.t("Cosa ascolta", "What it listens to")));
        Ui.Segmented src = srcSeg = new Ui.Segmented(this, new String[]{L.t("Musica del telefono", "Phone audio"), L.t("Microfono", "Microphone")}, Tuning.micMode ? 1 : 0);
        src.listener = i -> {
            Tuning.micMode = i == 1;
            saveBool("mic_mode", Tuning.micMode);
            if (CaptureService.running) toast(L.t("Ferma e riavvia per cambiare sorgente", "Stop and start again to change the source"));
            updateHomeChips();
        };
        col.addView(src, groupParams());
        col.addView(hint(L.t("Il microfono serve per la musica da TV, PC o casse esterne.", "Use the microphone for music from a TV, PC or external speakers.")));
        col.addView(cap(L.t("Reazione alla musica", "How it reacts")));
        LinearLayout g = group();
        LinearLayout tuning = new LinearLayout(this);
        tuning.setOrientation(LinearLayout.VERTICAL);
        g.addView(tuning, matchWrap());
        buildTuningSliders(tuning);
        TextView reset = pill(L.t("Ripristina valori audio", "Reset audio settings"), false, v -> {
            SharedPreferences.Editor e = prefs.edit();
            for (String k : TUNING_KEYS) e.remove(k);
            e.apply();
            loadTuning();
            tuning.removeAllViews();
            buildTuningSliders(tuning);
        });
        LinearLayout.LayoutParams rp = matchWrap();
        rp.topMargin = dp(10);
        g.addView(reset, rp);
        col.addView(g, groupParams());
        col.addView(cap(L.t("Batteria", "Battery")));
        LinearLayout g2 = group();
        toggleRow(g2, L.t("Risparmio batteria", "Battery saver"), L.t("25 aggiornamenti al secondo invece di 50", "25 updates per second instead of 50"), Tuning.batterySaver,
                on -> { Tuning.batterySaver = on; saveBool("battery_saver", on); });
        col.addView(g2, groupParams());
    }

    private void buildClockPage(LinearLayout col) {
        col.addView(hint(L.t("Per il word clock 11×10. Le parole si accendono a tempo con l'effetto \"Parole a tempo\"; la griglia si imposta da Dispositivi.",
                "For the 11×10 word clock. Words light up in time with the \"Words on the beat\" effect; set the grid in Devices.")));
        col.addView(cap(L.t("Cosa mostra", "What it shows")));
        LinearLayout g = group();
        toggleRow(g, L.t("Solo l'ora", "Only the time"), L.t("Gli effetti colorano solo le lettere dell'ora", "Effects only colour the letters of the time"), Tuning.clockTimeOnly,
                on -> { Tuning.clockTimeOnly = on; saveBool("clock_time", on); });
        col.addView(g, groupParams());
        col.addView(cap(L.t("Sul drop", "On the drop")));
        Ui.Segmented drop = new Ui.Segmented(this, new String[]{L.t("Niente", "Nothing"), L.t("Tutto acceso", "All lit"), L.t("Effetto 5 s", "Effect 5 s")}, Tuning.clockDrop);
        drop.listener = i -> { Tuning.clockDrop = i; save("clock_drop", i); };
        col.addView(drop, groupParams());
        col.addView(hint(L.t("\"Effetto 5 s\": per 5 secondi l'effetto si vede su tutte le lettere, poi torna l'ora.",
                "\"Effect 5 s\": for 5 seconds the effect shows on every letter, then the time comes back.")));
    }

    private void buildAutoPage(LinearLayout col) {
        col.addView(cap("Drop"));
        LinearLayout g = group();
        dropToggle = toggleRow(g, L.t("Riconosci i drop", "Detect drops"), L.t("Luci calme nella salita, lampo bianco sul drop", "Calm lights in the build-up, white flash on the drop"), Tuning.dropEffects,
                on -> { Tuning.dropEffects = on; saveBool("drop_fx", on); updateHomeChips(); });
        col.addView(g, groupParams());
        col.addView(cap(L.t("Cambio automatico effetto", "Automatic effect change")));
        int[] cyc = {0, 15, 30, 60};
        int ci = 0;
        for (int i = 0; i < cyc.length; i++) if (cyc[i] == Tuning.autoCycleSec) ci = i;
        Ui.Segmented cycle = cycleSeg = new Ui.Segmented(this, new String[]{L.t("Spento", "Off"), "15 s", "30 s", "60 s"}, ci);
        cycle.listener = i -> { Tuning.autoCycleSec = cyc[i]; save("auto_cycle", cyc[i]); updateHomeChips(); };
        col.addView(cycle, groupParams());
        col.addView(hint(L.t("Cambia effetto da solo, sempre sul battito.", "Changes effect by itself, always on the beat.")));
        col.addView(cap(L.t("Spegni col silenzio", "Stop on silence")));
        int[] off = {0, 5, 15, 30};
        int oi = 0;
        for (int i = 0; i < off.length; i++) if (off[i] == Tuning.autoOffMin) oi = i;
        Ui.Segmented auto = new Ui.Segmented(this, new String[]{L.t("Mai", "Never"), "5 min", "15 min", "30 min"}, oi);
        auto.listener = i -> { Tuning.autoOffMin = off[i]; save("auto_off", off[i]); };
        col.addView(auto, groupParams());
    }

    private void buildAdvancedPage(LinearLayout col) {
        LinearLayout g = group();
        buildAdvanced(g);
        col.addView(g, groupParams());
    }

    // ================================================================ sections

    private void buildAdvanced(LinearLayout box) {
        box.addView(subTitle(L.t("Forma dell'effetto", "Effect shape")));
        toggleRow(box, L.t("Specchia dal centro", "Mirror from the centre"), Tuning.mirror, on -> { Tuning.mirror = on; saveBool("d_mirror", on); });
        toggleRow(box, L.t("Energy: mescola i colori", "Energy: blend colours"), Tuning.additive, on -> { Tuning.additive = on; saveBool("d_additive", on); });
        slider(box, L.t("Sfocatura", "Blur"), 0, 10, Tuning.blur, String::valueOf, v -> { Tuning.blur = v; save("d_blur", v); });
        slider(box, L.t("Rotazione colori", "Colour roll"), 0, 10, Tuning.roll, v -> v == 0 ? "ferma" : String.valueOf(v),
                v -> { Tuning.roll = v; save("d_roll", v); });
        slider(box, L.t("Velocità di scorrimento", "Scroll speed"), 1, 10, Tuning.scrollSpeed, String::valueOf,
                v -> { Tuning.scrollSpeed = v; save("d_speed", v); });

        box.addView(subTitle(L.t("Effetti di WLED", "WLED effects")));
        TextView help = text(L.t("In alternativa agli effetti dell'app, il telefono può mandare solo l'audio ", "Instead of the app's effects, the phone can send just the audio ")
                + L.t("e lasciare l'effetto a WLED (Sound Reactive, Sync \"Receive\" porta 11988).", "and let WLED run the effect (Sound Reactive, Sync \"Receive\" port 11988)."), 12, TEXT_2, false);
        box.addView(help);
        LinearLayout wledBox = new LinearLayout(this);
        wledBox.setOrientation(LinearLayout.VERTICAL);
        wledBox.setVisibility(Tuning.directMode ? View.GONE : View.VISIBLE);
        wledSwitch = toggleRow(box, L.t("Usa gli effetti di WLED", "Use WLED's effects"), !Tuning.directMode, on -> {
            Tuning.directMode = !on;
            saveBool("mode_direct", !on);
            wledBox.setVisibility(on ? View.VISIBLE : View.GONE);
        });
        box.addView(wledBox, matchWrap());
        wledBox.addView(pill(L.t("Carica effetti audio di WLED", "Load WLED audio effects"), false, v -> loadEffects()), matchWrap());
        fxSpinner = new Spinner(this);
        fxSpinner.setOnItemSelectedListener(new AdapterView.OnItemSelectedListener() {
            @Override public void onItemSelected(AdapterView<?> parent, View view, int pos, long id) {
                if (fxIds.isEmpty() || pos >= fxIds.size()) return;
                int fx = fxIds.get(pos);
                if (fx == shownFx) return; // selection set by code, not by the user
                shownFx = fx;
                sendWled("{\"seg\":{\"fx\":" + fx + "}}");
            }
            @Override public void onNothingSelected(AdapterView<?> parent) { }
        });
        wledBox.addView(fxSpinner, matchWrap());
        slider(wledBox, L.t("Velocità effetto", "Effect speed"), 0, 255, prefs.getInt("wled_sx", 128), String::valueOf, v -> {
            prefs.edit().putInt("wled_sx", v).apply();
            sendWledDebounced("{\"seg\":{\"sx\":" + v + "}}");
        });
        slider(wledBox, L.t("Intensità effetto", "Effect intensity"), 0, 255, prefs.getInt("wled_ix", 180), String::valueOf, v -> {
            prefs.edit().putInt("wled_ix", v).apply();
            sendWledDebounced("{\"seg\":{\"ix\":" + v + "}}");
        });
    }

    private static final String[] TUNING_KEYS = {"t_range", "t_bass", "t_mid", "t_treble", "t_gate", "t_decay", "t_beat", "t_delay"};

    private void loadTuning() {
        Tuning.rangeDb = prefs.getInt("t_range", 24);
        Tuning.bassDb = prefs.getInt("t_bass", 0);
        Tuning.midDb = prefs.getInt("t_mid", 0);
        Tuning.trebleDb = prefs.getInt("t_treble", 0);
        Tuning.gate = prefs.getInt("t_gate", 0);
        Tuning.decay = prefs.getInt("t_decay", 75) / 100.0;
        Tuning.beatRatio = prefs.getInt("t_beat", 130) / 100.0;
        Tuning.delayMs = prefs.getInt("t_delay", 0);
        Tuning.directMode = prefs.getBoolean("mode_direct", true);
        Tuning.directEffect = Math.min(prefs.getInt("d_effect", 0), DirectEffects.NAMES.length - 1);
        Tuning.hue = prefs.getInt("d_hue", 0);
        Tuning.gradient = Math.min(prefs.getInt("d_gradient", 0), DirectEffects.GRADIENT_NAMES.length - 1);
        Tuning.mirror = prefs.getBoolean("d_mirror", true);
        Tuning.additive = prefs.getBoolean("d_additive", true);
        Tuning.blur = prefs.getInt("d_blur", 2);
        Tuning.roll = prefs.getInt("d_roll", 0);
        Tuning.scrollSpeed = prefs.getInt("d_speed", 3);
        Tuning.brightness = prefs.getInt("app_bri", 80) / 100.0;
        Tuning.micMode = prefs.getBoolean("mic_mode", false);
        Tuning.batterySaver = prefs.getBoolean("battery_saver", false);
        Tuning.autoCycleSec = prefs.getInt("auto_cycle", 0);
        Tuning.beatColors = prefs.getBoolean("beat_colors", false);
        Tuning.dropEffects = prefs.getBoolean("drop_fx", true);
        Tuning.clockTimeOnly = prefs.getBoolean("clock_time", false);
        Tuning.clockDrop = prefs.getInt("clock_drop", Tuning.CLOCK_DROP_SHOW);
        Tuning.autoOffMin = prefs.getInt("auto_off", 0);
        Tuning.disabled.clear();
        Tuning.disabled.addAll(prefs.getStringSet("dev_disabled", new java.util.HashSet<>()));
        Tuning.flipped.clear();
        Tuning.flipped.addAll(prefs.getStringSet("dev_flip", new java.util.HashSet<>()));
        try { customNames = new JSONObject(prefs.getString("dev_names", "{}")); } catch (Exception ignored) { }
        try {
            JSONObject hu = new JSONObject(prefs.getString("hue_users", "{}"));
            for (java.util.Iterator<String> it = hu.keys(); it.hasNext(); ) {
                String k = it.next();
                HueLink.users.put(k, hu.getString(k));
            }
        } catch (Exception ignored) { }
        Tuning.ledCount.clear();
        try {
            JSONObject lc = new JSONObject(prefs.getString("dev_leds", "{}"));
            for (java.util.Iterator<String> it = lc.keys(); it.hasNext(); ) {
                String k = it.next();
                Tuning.ledCount.put(k, lc.getInt(k));
            }
        } catch (Exception ignored) { }
        Tuning.matrixWidth.clear();
        try {
            JSONObject mw = new JSONObject(prefs.getString("dev_matrix", "{}"));
            for (java.util.Iterator<String> it = mw.keys(); it.hasNext(); ) {
                String k = it.next();
                Tuning.matrixWidth.put(k, mw.getInt(k));
            }
        } catch (Exception ignored) { }
        Tuning.deviceBrightness.clear();
        try {
            JSONObject db = new JSONObject(prefs.getString("dev_bri", "{}"));
            for (java.util.Iterator<String> it = db.keys(); it.hasNext(); ) {
                String k = it.next();
                Tuning.deviceBrightness.put(k, Math.max(5, Math.min(100, db.getInt(k))));
            }
        } catch (Exception ignored) { }
        Tuning.chain.clear();
        try {
            JSONArray ch = new JSONArray(prefs.getString("dev_chain", "[]"));
            for (int i = 0; i < ch.length(); i++) Tuning.chain.add(ch.getString(i));
        } catch (Exception ignored) { }
        Tuning.deviceEffect.clear();
        try {
            JSONObject de = new JSONObject(prefs.getString("dev_effect", "{}"));
            for (java.util.Iterator<String> it = de.keys(); it.hasNext(); ) {
                String k = it.next();
                int e = de.getInt(k);
                if (e >= 0 && e < DirectEffects.NAMES.length) Tuning.deviceEffect.put(k, e);
            }
        } catch (Exception ignored) { }
    }

    private void saveDeviceSettings() {
        try {
            JSONObject de = new JSONObject();
            for (Map.Entry<String, Integer> e : Tuning.deviceEffect.entrySet()) de.put(e.getKey(), e.getValue());
            prefs.edit()
                    .putStringSet("dev_disabled", new java.util.HashSet<>(Tuning.disabled))
                    .putStringSet("dev_flip", new java.util.HashSet<>(Tuning.flipped))
                    .putString("dev_effect", de.toString())
                    .putString("dev_bri", new JSONObject(new java.util.HashMap<String, Object>(Tuning.deviceBrightness)).toString())
                    .putString("dev_leds", new JSONObject(new java.util.HashMap<String, Object>(Tuning.ledCount)).toString())
                    .putString("dev_matrix", new JSONObject(new java.util.HashMap<String, Object>(Tuning.matrixWidth)).toString())
                    .putString("dev_chain", new JSONArray(Tuning.chain).toString())
                    .apply();
        } catch (Exception ignored) { }
    }

    private void buildTuningSliders(LinearLayout box) {
        slider(box, L.t("Reattività", "Responsiveness"), 0, 40, 50 - (int) Tuning.rangeDb, v -> Math.round(v * 2.5) + "%",
                v -> { Tuning.rangeDb = 50 - v; save("t_range", 50 - v); });
        slider(box, L.t("Bassi", "Bass"), 0, 24, (int) Tuning.bassDb + 12, v -> signedDb(v - 12),
                v -> { Tuning.bassDb = v - 12; save("t_bass", v - 12); });
        slider(box, L.t("Medi", "Mids"), 0, 24, (int) Tuning.midDb + 12, v -> signedDb(v - 12),
                v -> { Tuning.midDb = v - 12; save("t_mid", v - 12); });
        slider(box, L.t("Alti", "Highs"), 0, 24, (int) Tuning.trebleDb + 12, v -> signedDb(v - 12),
                v -> { Tuning.trebleDb = v - 12; save("t_treble", v - 12); });
        slider(box, L.t("Soglia rumore", "Noise gate"), 0, 150, (int) Tuning.gate, v -> Math.round(v / 2.55) + "%",
                v -> { Tuning.gate = v; save("t_gate", v); });
        slider(box, L.t("Scia", "Trail"), 50, 95, (int) Math.round(Tuning.decay * 100),
                v -> v <= 60 ? "corta" : (v >= 88 ? "lunga" : "media"), v -> { Tuning.decay = v / 100.0; save("t_decay", v); });
        slider(box, L.t("Sensibilità battito", "Beat sensitivity"), 0, 90, 200 - (int) Math.round(Tuning.beatRatio * 100),
                v -> Math.round(v / 0.9) + "%", v -> { Tuning.beatRatio = (200 - v) / 100.0; save("t_beat", 200 - v); });
        slider(box, L.t("Ritardo luci (casse Bluetooth)", "Light delay (Bluetooth speakers)"), 0, 50, Tuning.delayMs / 10, v -> (v * 10) + " ms",
                v -> { Tuning.delayMs = v * 10; save("t_delay", v * 10); });
        TextView calibrate = pill(L.t("Misura il ritardo in automatico", "Measure the delay automatically"), false,
                v -> DelayCalibrator.start(this, ms -> {
                    Tuning.delayMs = ms;
                    save("t_delay", ms);
                    box.removeAllViews();
                    buildTuningSliders(box);
                }));
        LinearLayout.LayoutParams clp = matchWrap();
        clp.topMargin = dp(8);
        box.addView(calibrate, clp);
    }

    // ================================================================ effect tiles & gradients

    private LinearLayout favRow;

    // ---- favourites: effect + colours + shape, saved by name
    private static final String[] SCENE_INT_KEYS = {"d_effect", "d_gradient", "d_hue", "d_blur", "d_roll", "d_speed"};

    private JSONArray loadFavourites() {
        try { return new JSONArray(prefs.getString("favourites", "[]")); } catch (Exception e) { return new JSONArray(); }
    }

    private void renderFavourites() {
        for (LinearLayout target : new LinearLayout[]{favRow, favRow2}) {
            if (target == null) continue;
            target.removeAllViews();
            JSONArray favs = loadFavourites();
            for (int i = 0; i < favs.length(); i++) {
                JSONObject f = favs.optJSONObject(i);
                if (f == null) continue;
                int index = i;
                TextView chip = chip(f.optString("name", L.t("Preferito", "Favourite")), v -> applyFavourite(f));
                chip.setPadding(dp(18), dp(12), dp(18), dp(12));
                chip.setOnLongClickListener(v -> {
                    new AppDialog(this).setTitle(L.t("Cancellare \"", "Delete \"") + f.optString("name") + "\"?")
                            .setPositiveButton(L.t("Cancella", "Delete"), (d, w) -> {
                                JSONArray all = loadFavourites();
                                all.remove(index);
                                prefs.edit().putString("favourites", all.toString()).apply();
                                renderFavourites();
                            })
                            .setNegativeButton(L.t("Annulla", "Cancel"), null).show();
                    return true;
                });
                LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT);
                lp.rightMargin = dp(8);
                target.addView(chip, lp);
            }
            TextView add = chip(L.t("+  Salva scena", "+  Save scene"), v -> saveFavourite());
            add.setPadding(dp(18), dp(12), dp(18), dp(12));
            GradientDrawable d = new GradientDrawable();
            d.setColor(0x00000000);
            d.setStroke(dp(1), 0x40FFFFFF, dp(5), dp(4));
            d.setCornerRadius(dp(20));
            add.setBackground(Motion.ripple(d));
            target.addView(add);
        }
    }

    private void saveFavourite() {
        EditText in = new EditText(this);
        in.setHint(L.t("es. Festa, Relax, Film", "e.g. Party, Relax, Movie"));
        in.setText(DirectEffects.NAMES[Tuning.directEffect]);
        new AppDialog(this).setTitle(L.t("Nome del preferito", "Favourite name")).setView(in)
                .setPositiveButton(L.t("Salva", "Save"), (d, w) -> {
                    try {
                        JSONObject f = new JSONObject();
                        f.put("name", in.getText().toString().trim().isEmpty() ? L.t("Preferito", "Favourite") : in.getText().toString().trim());
                        f.put("d_effect", Tuning.directEffect);
                        f.put("d_gradient", Tuning.gradient);
                        f.put("d_hue", Tuning.hue);
                        f.put("d_blur", Tuning.blur);
                        f.put("d_roll", Tuning.roll);
                        f.put("d_speed", Tuning.scrollSpeed);
                        f.put("d_mirror", Tuning.mirror);
                        f.put("d_additive", Tuning.additive);
                        JSONArray all = loadFavourites();
                        all.put(f);
                        prefs.edit().putString("favourites", all.toString()).apply();
                        renderFavourites();
                    } catch (Exception ignored) { }
                })
                .setNegativeButton(L.t("Annulla", "Cancel"), null).show();
    }

    private void applyFavourite(JSONObject f) {
        SharedPreferences.Editor e = prefs.edit();
        for (String k : SCENE_INT_KEYS) if (f.has(k)) e.putInt(k, f.optInt(k));
        if (f.has("d_mirror")) e.putBoolean("d_mirror", f.optBoolean("d_mirror"));
        if (f.has("d_additive")) e.putBoolean("d_additive", f.optBoolean("d_additive"));
        e.putBoolean("mode_direct", true);
        e.apply();
        // rebuild the screen so every control shows the loaded values, on the same page
        restorePage = currentPage;
        recreate();
    }


    private void selectEffect(int index) {
        Tuning.directEffect = index;
        save("d_effect", index);
        if (!Tuning.directMode) {
            if (wledSwitch != null) wledSwitch.setChecked(false); // listener switches back to app effects
            toast(L.t("Uso gli effetti dell'app", "Using the app's effects"));
        }
        boolean onRail = false;
        if (fxRail != null) for (int i = 0; i < fxRail.getChildCount(); i++) if ((int) fxRail.getChildAt(i).getTag() == index) onRail = true;
        if (fxRail != null && !onRail) renderFxRail();
        updateEffectTiles();
        updateHueVisibility();
        updateStage(true);
        updateBeatHint();
    }

    private final java.util.Set<View> selectedTiles = new java.util.HashSet<>();

    /** Highlights the playing effect everywhere it is shown (home cards, effects list). */
    private void updateEffectTiles() {
        int c0 = LiveViews.palette(0), c1 = LiveViews.palette(1);
        for (View t : effectTiles) {
            boolean sel = (int) t.getTag() == Tuning.directEffect;
            boolean card = t.getParent() == fxRail;
            GradientDrawable d = sel
                    ? new GradientDrawable(GradientDrawable.Orientation.TL_BR, new int[]{LiveViews.withAlpha(c0, 0.34f), LiveViews.withAlpha(c1, 0.22f)})
                    : new GradientDrawable();
            if (!sel) d.setColor(card ? 0xCC1B1E2A : 0x00000000);
            d.setCornerRadius(dp(18));
            if (sel) d.setStroke(dp(2), LiveViews.lerpColor(LiveViews.lerpColor(c0, ACCENT, 0.4f), 0xFFFFFFFF, 0.3f));
            t.setBackground(Motion.ripple(d));
            if (sel && !selectedTiles.contains(t)) Motion.pop(t);
            if (sel) selectedTiles.add(t); else selectedTiles.remove(t);
        }
    }

    private void updateGradientChips() {
        for (Ui.Orb o : orbs) o.setSelected2((int) o.getTag() == Tuning.gradient);
        for (TextView l : orbLabels) l.setTextColor((int) l.getTag() == Tuning.gradient ? TEXT : TEXT_2);
    }

    private void updateHueVisibility() {
        if (hueRow != null) hueRow.setVisibility(Tuning.directEffect == DirectEffects.PULSE ? View.VISIBLE : View.GONE);
    }

    // ================================================================ devices

    private void loadDevices() {
        devices.clear();
        try {
            JSONObject o = new JSONObject(prefs.getString("devices", "{}"));
            JSONArray order = o.optJSONArray("order");
            if (order != null) {
                for (int i = 0; i < order.length(); i++) {
                    String ip = order.getString(i);
                    devices.put(ip, o.optString(ip, ip + "|"));
                }
            }
        } catch (Exception ignored) { }
        if (devices.isEmpty()) {
            // migrate the IP list of older versions
            for (String t : prefs.getString("targets", "").split("[,;\\s]+")) {
                if (!t.trim().isEmpty()) devices.put(t.trim(), t.trim() + "|");
            }
            saveDevices();
        }
    }

    private void saveDevices() {
        try {
            JSONObject o = new JSONObject();
            JSONArray order = new JSONArray();
            for (Map.Entry<String, String> e : devices.entrySet()) {
                order.put(e.getKey());
                o.put(e.getKey(), e.getValue());
            }
            o.put("order", order);
            prefs.edit().putString("devices", o.toString()).putString("targets", String.join(",", devices.keySet())).apply();
        } catch (Exception ignored) { }
    }

    private void renderDevices() {
        if (countChip != null) {
            int on = 0;
            for (String k : devices.keySet()) if (!Tuning.disabled.contains(k)) on++;
            countChip.setText("  " + on + (on == 1 ? L.t(" luce", " light") : L.t(" luci", " lights")) + "   ");
        }
        if (deviceChips == null) return;
        deviceChips.removeAllViews();
        if (devices.isEmpty() && discovered.isEmpty()) {
            TextView empty = text(L.t("Nessun dispositivo. Premi \"Cerca in rete\".", "No devices. Tap \"Search network\"."), 13, TEXT_2, false);
            empty.setPadding(0, dp(4), 0, dp(4));
            deviceChips.addView(empty);
        }
        for (Map.Entry<String, String> e : devices.entrySet()) {
            String key = e.getKey();
            String ip = ColorLight.hostOf(key);
            String[] info = e.getValue().split("\\|", -1);
            String name = customNames.has(key) ? customNames.optString(key)
                    : info[0].isEmpty() || info[0].equals(key) ? ip : info[0];
            String kind = key.startsWith("y:") ? "Yeelight · " : key.startsWith("g:") ? "Govee · "
                    : key.startsWith("h:") ? "Philips Hue · " : (info.length > 1 && !info[1].isEmpty() && !info[1].equals("0") ? info[1] + " LED · " : "");
            Integer fx = Tuning.deviceEffect.get(key);
            String extra = fx != null ? " · " + DirectEffects.NAMES[fx] : "";
            if (Tuning.flipped.contains(key)) extra += L.t(" · invertito", " · reversed");
            Integer bri = Tuning.deviceBrightness.get(key);
            if (bri != null) extra += " · " + bri + "%";
            int link = Tuning.chain.indexOf(key);
            if (link >= 0 && Tuning.chain.size() >= 2) extra += L.t(" · striscia unica ", " · joined strip ") + (link + 1) + "/" + Tuning.chain.size();
            boolean clock = Tuning.matrixWidth.containsKey(key) || name.toLowerCase(java.util.Locale.ROOT).contains("orolog") || name.toLowerCase(java.util.Locale.ROOT).contains("clock");
            View r = deviceRow(clock ? Ui.Icon.CLOCK : Ui.Icon.BULB, !Tuning.disabled.contains(key), name, kind + ip + extra, true, v -> deviceOptions(key, name));
            Ui.Toggle sw = new Ui.Toggle(this, !Tuning.disabled.contains(key));
            sw.setContentDescription(name);
            sw.listener = on -> setDeviceOn(key, on);
            ((LinearLayout) r).addView(sw);
            deviceChips.addView(r);
        }
        for (Map.Entry<String, String> e : discovered.entrySet()) {
            if (devices.containsKey(e.getKey())) continue;
            String key = e.getKey();
            String sub = key.startsWith("y:") ? L.t("Yeelight trovata · tocca per aggiungere", "Yeelight found · tap to add")
                    : key.startsWith("g:") ? L.t("Govee trovata · tocca per aggiungere", "Govee found · tap to add")
                    : key.startsWith("hb:") ? L.t("Bridge Philips Hue · tocca per associare", "Philips Hue bridge · tap to pair")
                    : L.t("WLED trovato · tocca per aggiungere", "WLED found · tap to add");
            deviceChips.addView(deviceRow(Ui.Icon.PLUS, false, e.getValue(), sub, false,
                    v -> { if (key.startsWith("hb:")) pairHue(key.substring(3)); else addDevice(key); }));
        }
    }

    private View deviceRow(Ui.Icon icon, boolean lit, String title, String subtitle, boolean added, View.OnClickListener click) {
        LinearLayout r = row();
        r.setGravity(Gravity.CENTER_VERTICAL);
        r.setPadding(dp(10), dp(10), dp(10), dp(10));
        GradientDrawable d = new GradientDrawable();
        d.setColor(Color.TRANSPARENT);
        d.setCornerRadius(dp(16));
        if (!added) d.setStroke(dp(1), 0x33FFFFFF, dp(6), dp(4));
        r.setBackground(Motion.ripple(d));
        Ui.IconView ic = new Ui.IconView(this, icon, lit || !added ? 0xFFCBB6FF : 0xFF5D6378);
        ic.setPadding(dp(9), dp(9), dp(9), dp(9));
        GradientDrawable ib = new GradientDrawable();
        ib.setColor(lit || !added ? 0x2A8B5CF6 : 0x14FFFFFF);
        ib.setCornerRadius(dp(13));
        ic.setBackground(ib);
        r.addView(ic, new LinearLayout.LayoutParams(dp(42), dp(42)));
        // the icon breathes while the app is sending to this light
        if (added && lit && CaptureService.running && Ui.animationsOn()) {
            android.animation.ObjectAnimator glow = android.animation.ObjectAnimator.ofFloat(ic, View.ALPHA, 1f, 0.45f);
            glow.setDuration(800);
            glow.setRepeatMode(android.animation.ValueAnimator.REVERSE);
            glow.setRepeatCount(android.animation.ValueAnimator.INFINITE);
            glow.start();
        }
        Motion.press(r);
        LinearLayout col = new LinearLayout(this);
        col.setOrientation(LinearLayout.VERTICAL);
        col.setPadding(dp(14), 0, dp(8), 0);
        col.addView(text(title, 15, TEXT, true));
        TextView st = text(subtitle, 12, TEXT_2, false);
        st.setMaxLines(2);
        col.addView(st);
        r.addView(col, weight());
        r.setOnClickListener(v -> { Ui.tap(v); click.onClick(v); });
        LinearLayout.LayoutParams lp = matchWrap();
        lp.bottomMargin = dp(2);
        r.setLayoutParams(lp);
        return r;
    }

    private void askIp() {
        String[] types = {L.t("WLED (o ESPHome, orologio…)", "WLED (or ESPHome, clock…)"), "Yeelight", "Govee", "Philips Hue (bridge)"};
        new AppDialog(this)
                .setTitle(L.t("Che dispositivo è?", "What kind of device?"))
                .setItems(types, (d, which) -> askIpFor(which))
                .show();
    }

    private void askIpFor(int type) {
        EditText in = new EditText(this);
        in.setHint(L.t("es. 192.168.1.50", "e.g. 192.168.1.50"));
        in.setInputType(InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_VARIATION_URI);
        String[] hints = {null, L.t("Serve \"Controllo LAN\" attivo nell'app Yeelight.", "Needs \"LAN Control\" switched on in the Yeelight app."),
                L.t("Serve \"LAN Control\" attivo per la luce nell'app Govee Home.", "Needs \"LAN Control\" switched on for the light in the Govee Home app."),
                L.t("Indirizzo del bridge Hue: poi ti chiederò di premere il suo pulsante.", "Address of the Hue bridge: you will then be asked to press its button.")};
        AppDialog b = new AppDialog(this)
                .setTitle(L.t("Indirizzo IP", "IP address"))
                .setView(in)
                .setPositiveButton(L.t("Aggiungi", "Add"), (d, w) -> {
                    String ip = in.getText().toString().trim();
                    if (ip.isEmpty()) return;
                    if (type == 0) addDevice(ip);
                    else if (type == 1) addDevice("y:" + ip);
                    else if (type == 2) addDevice("g:" + ip);
                    else pairHue(ip);
                })
                .setNegativeButton(L.t("Annulla", "Cancel"), null);
        if (hints[type] != null) b.setMessage(hints[type]);
        b.show();
    }

    /** Hue: press the bridge's link button, then the app creates a user and adds every colour light. */
    private void pairHue(String bridge) {
        new AppDialog(this)
                .setTitle(L.t("Associa il bridge Hue", "Pair the Hue bridge"))
                .setMessage(L.t("Premi il pulsante rotondo sul bridge Philips Hue, poi tocca Continua entro 30 secondi.", "Press the round button on the Philips Hue bridge, then tap Continue within 30 seconds."))
                .setPositiveButton(L.t("Continua", "Continue"), (d, w) -> net.execute(() -> {
                    try {
                        String user = HueLink.users.containsKey(bridge) ? HueLink.users.get(bridge) : HueLink.pair(bridge);
                        Map<String, String> lights = HueLink.lights(bridge, user);
                        ui.post(() -> {
                            HueLink.users.put(bridge, user);
                            saveHueUsers();
                            discovered.remove("hb:" + bridge);
                            for (Map.Entry<String, String> l : lights.entrySet()) {
                                String key = "h:" + bridge + "#" + l.getKey();
                                if (!devices.containsKey(key)) devices.put(key, l.getValue() + "|");
                            }
                            saveDevices();
                            renderDevices();
                            toast(lights.isEmpty() ? L.t("Nessuna luce colorata sul bridge", "No colour lights on the bridge") : lights.size() + L.t(" luci Hue aggiunte (spegni quelle che non vuoi)", " Hue lights added (switch off the ones you don't want)"));
                        });
                    } catch (Exception e) {
                        toast("Hue: " + e.getMessage());
                    }
                }))
                .setNegativeButton(L.t("Annulla", "Cancel"), null)
                .show();
    }

    private void saveHueUsers() {
        prefs.edit().putString("hue_users", new JSONObject(new HashMap<String, Object>(HueLink.users)).toString()).apply();
    }

    private void addDevice(String ip) {
        devices.put(ip, discovered.containsKey(ip) ? discovered.get(ip) + "|" : ip + "|");
        saveDevices();
        renderDevices();
        refreshDeviceInfo();
        if (CaptureService.running) toast(L.t("Ferma e riavvia per includere il nuovo dispositivo", "Stop and start again to include the new device"));
    }

    /** Switches a device on/off without removing it: the app stops sending to it and turns its light off. */
    private void setDeviceOn(String key, boolean on) {
        if (on) Tuning.disabled.remove(key);
        else Tuning.disabled.add(key);
        saveDeviceSettings();
        net.execute(() -> {
            if (key.startsWith("y:")) {
                if (!CaptureService.running) YeelightLink.power(key.substring(2), on);
            } else if (key.startsWith("g:")) {
                if (!CaptureService.running) GoveeLink.power(key.substring(2), on);
            } else if (key.startsWith("h:")) {
                String[] p = key.substring(2).split("#", 2);
                if (!CaptureService.running && p.length == 2) HueLink.power(p[0], p[1], on);
            } else {
                try { httpPost("http://" + key + "/json/state", "{\"on\":" + on + "}"); } catch (Exception ignored) { }
            }
        });
        renderDevices();
    }

    private void deviceOptions(String key, String name) {
        Integer cur = Tuning.deviceEffect.get(key);
        String[] items = {
                L.t("Effetto: ", "Effect: ") + (cur == null ? L.t("come gli altri", "same as the others") : DirectEffects.NAMES[cur]),
                Tuning.flipped.contains(key) ? L.t("Direzione: invertita (tocca per normale)", "Direction: reversed (tap for normal)") : L.t("Direzione: normale (tocca per invertire)", "Direction: normal (tap to reverse)"),
                L.t("Togli dispositivo", "Remove device"),
                key.startsWith("y:") ? L.t("Prova luce (controlla il collegamento)", "Test light (check the connection)")
                        : L.t("Numero di LED: ", "Number of LEDs: ") + (Tuning.ledCount.containsKey(key) ? Tuning.ledCount.get(key) : L.t("automatico", "automatic")),
                L.t("Forma: ", "Shape: ") + (Tuning.matrixWidth.containsKey(key) ? L.t("griglia da ", "grid of ") + Tuning.matrixWidth.get(key) + L.t(" colonne", " columns") : L.t("striscia", "strip")),
        };
        if (key.startsWith("y:")) items = java.util.Arrays.copyOf(items, 4);
        else if (ColorLight.isColorKey(key)) items = java.util.Arrays.copyOf(items, 3);
        String[] withRename = new String[items.length + 2];
        withRename[0] = L.t("Rinomina", "Rename");
        Integer own = Tuning.deviceBrightness.get(key);
        withRename[1] = L.t("Luminosità: ", "Brightness: ") + (own == null ? 100 : own) + "%";
        System.arraycopy(items, 0, withRename, 2, items.length);
        new AppDialog(this)
                .setTitle(name)
                .setItems(withRename, (d, pick) -> {
                    int which = pick - 2;
                    if (pick == 0) askRename(key, name);
                    else if (pick == 1) askDeviceBrightness(key, name);
                    else if (which == 3 && key.startsWith("y:")) testYeelight(key.substring(2), name);
                    else if (which == 3) askLedCount(key, name);
                    else if (which == 4) askMatrix(key, name);
                    else if (which == 0) chooseDeviceEffect(key, name);
                    else if (which == 1) {
                        if (!Tuning.flipped.remove(key)) Tuning.flipped.add(key);
                        saveDeviceSettings();
                        renderDevices();
                    } else confirmRemove(key, name);
                })
                .show();
    }

    private String displayName(String key) {
        if (customNames.has(key)) return customNames.optString(key);
        String v = devices.get(key);
        String n = v != null ? v.split("\\|", -1)[0] : "";
        return n.isEmpty() || n.equals(key) ? ColorLight.hostOf(key) : n;
    }

    /** One ping run: {avg, max, loss%} or null when ping is not available. */
    private static double[] ping(String ip) {
        try {
            Process pr = new ProcessBuilder("ping", "-c", "20", "-i", "0.2", "-W", "1", ip).redirectErrorStream(true).start();
            StringBuilder out = new StringBuilder();
            try (java.io.BufferedReader r = new java.io.BufferedReader(new java.io.InputStreamReader(pr.getInputStream()))) {
                String line;
                while ((line = r.readLine()) != null) out.append(line).append('\n');
            }
            pr.waitFor();
            String o = out.toString();
            double loss = 100;
            java.util.regex.Matcher m = java.util.regex.Pattern.compile("([\\d.]+)% packet loss").matcher(o);
            if (m.find()) loss = Double.parseDouble(m.group(1));
            m = java.util.regex.Pattern.compile("= ([\\d.]+)/([\\d.]+)/([\\d.]+)").matcher(o);
            if (m.find()) return new double[]{Double.parseDouble(m.group(2)), Double.parseDouble(m.group(3)), loss};
            return new double[]{-1, -1, loss};
        } catch (Exception e) {
            return null;
        }
    }

    /**
     * Live report: the app's own timing (while running) and a ping of every device, refreshed until closed.
     * Ends with plain-language advice.
     */
    private void showDiagnostics() {
        TextView tv = text(L.t("Misuro…", "Measuring…"), 13, TEXT, false);
        tv.setTypeface(android.graphics.Typeface.MONOSPACE);
        tv.setPadding(dp(20), dp(12), dp(20), dp(12));
        tv.setTextIsSelectable(true);
        android.widget.ScrollView sv = new android.widget.ScrollView(this);
        sv.addView(tv);
        Map<String, double[]> pings = new java.util.concurrent.ConcurrentHashMap<>();
        Map<String, Integer> rounds = new java.util.concurrent.ConcurrentHashMap<>();
        final boolean[] open = {true};
        List<String> keys = new ArrayList<>(devices.keySet());
        for (String key : keys) {
            new Thread(() -> {
                String ip = ColorLight.hostOf(key);
                while (open[0]) {
                    double[] r = ping(ip);
                    if (r == null) { pings.put(key, new double[]{-2, 0, 0}); return; }
                    pings.put(key, r);
                    rounds.merge(key, 1, Integer::sum);
                }
            }, "ping-" + key).start();
        }
        AppDialog dlg = new AppDialog(this)
                .setTitle(L.t("Diagnostica", "Diagnostics"))
                .setView(sv)
                .setPositiveButton(L.t("Chiudi", "Close"), null)
                .setOnDismissListener(d -> open[0] = false)
                .show();
        Runnable tick = new Runnable() {
            @Override public void run() {
                if (!open[0]) return;
                tv.setText(diagnosticsReport(keys, pings, rounds));
                ui.postDelayed(this, 1000);
            }
        };
        ui.post(tick);
    }

    private String diagnosticsReport(List<String> keys, Map<String, double[]> pings, Map<String, Integer> rounds) {
        StringBuilder b = new StringBuilder();
        List<String> advice = new ArrayList<>();
        b.append(L.t("TELEFONO\n", "PHONE\n"));
        if (CaptureService.running && CaptureService.statFps > 0) {
            b.append(String.format(java.util.Locale.ITALY, L.t("Aggiornamenti/s  %.0f  (ideale 50)\n", "Updates/s        %.0f  (ideal 50)\n"), CaptureService.statFps));
            b.append(String.format(java.util.Locale.ITALY, L.t("Pausa massima    %.0f ms (ideale ~20)\n", "Longest pause    %.0f ms (ideal ~20)\n"), CaptureService.statMaxGapMs));
            b.append(String.format(java.util.Locale.ITALY, L.t("Calcolo          %.1f ms per aggiornamento\n", "Processing       %.1f ms per update\n"), CaptureService.statProcMs));
            b.append(String.format(java.util.Locale.ITALY, L.t("Buffer audio     %.0f ms\n", "Audio buffer     %.0f ms\n"), CaptureService.statBufferMs));
            b.append(String.format(java.util.Locale.ITALY, L.t("Ritardo impostato %d ms\n", "Delay setting    %d ms\n"), Tuning.delayMs));
            b.append(L.t("Errori di invio  ", "Send errors      ")).append(CaptureService.statSendErrors).append('\n');
            if (CaptureService.statFps < 45) advice.add(L.t("Il telefono non riesce a stare dietro (meno di 45 aggiornamenti/s): chiudi altre app o disattiva il risparmio energetico per LedSync.", "The phone cannot keep up (under 45 updates/s): close other apps or turn off battery saving for LedSync."));
            if (CaptureService.statMaxGapMs > 80) advice.add(L.t("Ci sono pause lunghe nel telefono: spesso è il risparmio batteria. Imposta LedSync come \"Senza restrizioni\" nelle impostazioni batteria.", "The phone has long pauses, often battery saving: set LedSync to \"Unrestricted\" in the battery settings."));
            if (Tuning.delayMs > 0) advice.add(L.t("Lo slider Ritardo è a ", "The Delay slider is at ") + Tuning.delayMs + L.t(" ms: le luci vengono ritardate apposta. Mettilo a 0 se non usi casse Bluetooth.", " ms: the lights are delayed on purpose. Set it to 0 if you don't use Bluetooth speakers."));
            if (CaptureService.statSendErrors > 0) advice.add(L.t("Ci sono errori di invio: il Wi-Fi del telefono ha avuto problemi.", "There are send errors: the phone's Wi-Fi had problems."));
        } else {
            b.append(L.t("Premi Avvia e fai partire la musica per misurare anche il telefono.\n", "Tap Start and play some music to measure the phone too.\n"));
        }
        b.append(L.t("\nRETE (ping, 20 prove ogni 4 s)\n", "\nNETWORK (ping, 20 tries every 4 s)\n"));
        for (String key : keys) {
            String name = displayName(key);
            double[] p = pings.get(key);
            b.append(name).append('\n');
            if (p == null) { b.append(L.t("   misuro…\n", "   measuring…\n")); continue; }
            if (p[0] == -2) { b.append(L.t("   ping non disponibile su questo telefono\n", "   ping not available on this phone\n")); continue; }
            if (p[0] < 0) {
                b.append(L.t("   NON RISPONDE (persi 100%)\n", "   NOT RESPONDING (100% lost)\n"));
                advice.add(name + L.t(" non risponde: è spenta, ha cambiato IP o è fuori portata del Wi-Fi.", " is not responding: it is off, has a new IP or is out of Wi-Fi range."));
                continue;
            }
            b.append(String.format(java.util.Locale.ITALY, L.t("   medio %.0f ms · max %.0f ms · persi %.0f%%  [giro %d]\n", "   avg %.0f ms · max %.0f ms · lost %.0f%%  [round %d]\n"),
                    p[0], p[1], p[2], rounds.getOrDefault(key, 0)));
            if (p[2] >= 10) advice.add(name + L.t(" perde il ", " loses ") + Math.round(p[2]) + L.t("% dei pacchetti: segnale Wi-Fi debole. Avvicinala al router o aggiungi un ripetitore; su WLED attiva anche \"Disable WiFi sleep\".", "% of packets: weak Wi-Fi. Move it closer to the router or add a repeater; on WLED also enable \"Disable WiFi sleep\"."));
            else if (p[1] > 150 || p[0] > 40) advice.add(name + L.t(" ha una connessione lenta o a strappi (fino a ", " has a slow or jerky connection (up to ") + Math.round(p[1]) + L.t(" ms): per questo può andare in ritardo o a scatti. Su WLED attiva \"Disable WiFi sleep\" (Config → WiFi Setup).", " ms): that is why it can lag or stutter. On WLED enable \"Disable WiFi sleep\" (Config → WiFi Setup)."));
        }
        b.append(L.t("\nCOSA FARE\n", "\nWHAT TO DO\n"));
        if (advice.isEmpty()) b.append(CaptureService.running
                ? L.t("Tutto nella norma. Se senti ancora ritardo, è il tempo dell'audio di Android (~50-100 ms, non eliminabile).\n", "All normal. If you still notice a delay, it is Android's audio latency (~50-100 ms, cannot be removed).\n")
                : L.t("Per ora nessun problema di rete.\n", "No network problems so far.\n"));
        for (String a : advice) b.append("• ").append(a).append('\n');
        return b.toString();
    }

    /** Names chosen by the user, key -> name; they win over the name the device reports. */
    private JSONObject customNames = new JSONObject();

    private void askRename(String key, String name) {
        EditText in = new EditText(this);
        in.setText(name);
        in.setSelectAllOnFocus(true);
        in.setInputType(InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_FLAG_CAP_SENTENCES);
        new AppDialog(this)
                .setTitle(L.t("Rinomina", "Rename"))
                .setView(in)
                .setPositiveButton(L.t("Salva", "Save"), (d, w) -> {
                    String v = in.getText().toString().trim();
                    try {
                        if (v.isEmpty()) customNames.remove(key);
                        else customNames.put(key, v);
                    } catch (Exception ignored) { }
                    prefs.edit().putString("dev_names", customNames.toString()).apply();
                    renderDevices();
                })
                .setNegativeButton(L.t("Annulla", "Cancel"), null)
                .show();
    }

    /** LED grids (e.g. the word clock, 11 columns): equalizer as columns, other effects as rings from the centre. */
    private void askMatrix(String key, String name) {
        EditText in = new EditText(this);
        in.setHint(L.t("es. 11 per l'orologio a parole", "e.g. 11 for a word clock"));
        in.setInputType(InputType.TYPE_CLASS_NUMBER);
        if (Tuning.matrixWidth.containsKey(key)) in.setText(String.valueOf(Tuning.matrixWidth.get(key)));
        new AppDialog(this)
                .setTitle(L.t("Griglia di LED", "LED grid"))
                .setMessage(L.t("Se ", "If ") + name + L.t(" è una griglia (LED riga per riga dall'alto a sinistra), scrivi quante colonne ha. ", " is a grid (LEDs row by row from the top left), enter how many columns it has. ")
                        + L.t("Equalizer e Bands diventano colonne, gli altri effetti cerchi dal centro. Vuoto = striscia.", "Equalizer and Bands become columns, other effects rings from the centre. Empty = strip."))
                .setView(in)
                .setPositiveButton(L.t("Salva", "Save"), (d, w) -> {
                    int n = 0;
                    try { n = Integer.parseInt(in.getText().toString().trim()); } catch (Exception ignored) { }
                    if (n > 1 && n <= 200) Tuning.matrixWidth.put(key, n);
                    else Tuning.matrixWidth.remove(key);
                    saveDeviceSettings();
                    renderDevices();
                })
                .setNegativeButton(L.t("Annulla", "Cancel"), null)
                .show();
    }

    /** For lights that are not WLED (e.g. ESPHome with the "wled" effect) the LED count cannot be read, so it is typed here. */
    /** Language: automatic (phone), Italian or English. The app restarts so every text is rebuilt. */
    private void chooseLanguage() {
        String cur = prefs.getString("lang", "");
        String[] codes = {"", "it", "en"};
        String[] labels = {(cur.isEmpty() ? "● " : "") + L.t("Automatica (lingua del telefono)", "Automatic (phone language)"),
                (cur.equals("it") ? "● " : "") + "Italiano", (cur.equals("en") ? "● " : "") + "English"};
        new AppDialog(this)
                .setTitle(L.t("Lingua", "Language"))
                .setItems(labels, (d, which) -> {
                    if (codes[which].equals(cur)) return;
                    prefs.edit().putString("lang", codes[which]).commit();
                    // restart the app process: all texts (effect names included) are built once at start
                    Intent restart = Intent.makeRestartActivityTask(getComponentName());
                    startActivity(restart);
                    Runtime.getRuntime().exit(0);
                })
                .setNegativeButton(L.t("Annulla", "Cancel"), null)
                .show();
    }

    /** Brightness of one light, applied live while the slider moves. */
    private void askDeviceBrightness(String key, String name) {
        Integer cur = Tuning.deviceBrightness.get(key);
        int start = cur == null ? 100 : cur;
        LinearLayout box = new LinearLayout(this);
        box.setOrientation(LinearLayout.VERTICAL);
        TextView val = text(start + "%", 22, TEXT, true);
        val.setGravity(Gravity.CENTER);
        box.addView(val, matchWrap());
        SeekBar bar = new SeekBar(this);
        bar.setMax(95);
        bar.setProgress(start - 5);
        bar.setProgressTintList(ColorStateList.valueOf(ACCENT));
        bar.setThumbTintList(ColorStateList.valueOf(ACCENT_2));
        bar.setPadding(dp(8), dp(16), dp(8), dp(8));
        bar.setOnSeekBarChangeListener(new SeekBar.OnSeekBarChangeListener() {
            @Override public void onProgressChanged(SeekBar s, int p, boolean fromUser) {
                int v = p + 5;
                val.setText(v + "%");
                if (v >= 100) Tuning.deviceBrightness.remove(key); else Tuning.deviceBrightness.put(key, v);
            }
            @Override public void onStartTrackingTouch(SeekBar s) { }
            @Override public void onStopTrackingTouch(SeekBar s) { saveDeviceSettings(); renderDevices(); }
        });
        box.addView(bar, matchWrap());
        new AppDialog(this)
                .setTitle(L.t("Luminosità di ", "Brightness of ") + name)
                .setMessage(L.t("In proporzione alla luminosità generale (100% = uguale alle altre). Vale per gli effetti dell'app.", "Relative to the overall brightness (100% = same as the others). Works with the app's effects."))
                .setView(box)
                .setPositiveButton(L.t("Fatto", "Done"), null)
                .show();
    }

    private void askLedCount(String key, String name) {
        EditText in = new EditText(this);
        in.setHint(L.t("vuoto = leggilo dal WLED", "empty = read it from WLED"));
        in.setInputType(InputType.TYPE_CLASS_NUMBER);
        if (Tuning.ledCount.containsKey(key)) in.setText(String.valueOf(Tuning.ledCount.get(key)));
        new AppDialog(this)
                .setTitle(L.t("Quanti LED ha " + name + "?", "How many LEDs does " + name + " have?"))
                .setMessage(L.t("Serve solo per luci che non sono WLED, ad esempio ESPHome.", "Only needed for lights that are not WLED, e.g. ESPHome."))
                .setView(in)
                .setPositiveButton(L.t("Salva", "Save"), (d, w) -> {
                    String v = in.getText().toString().trim();
                    int n = 0;
                    try { n = Integer.parseInt(v); } catch (Exception ignored) { }
                    if (n > 0 && n <= 2000) Tuning.ledCount.put(key, n);
                    else Tuning.ledCount.remove(key);
                    saveDeviceSettings();
                    renderDevices();
                    if (CaptureService.running) toast(L.t("Ferma e riavvia per applicare", "Stop and start again to apply"));
                })
                .setNegativeButton(L.t("Annulla", "Cancel"), null)
                .show();
    }

    /** Runs YeelightLink.test and shows the report; the strip should flash red, green, then blue/red. */
    private void testYeelight(String ip, String name) {
        if (CaptureService.running) {
            toast(L.t("Premi Ferma prima della prova", "Tap Stop before the test"));
            return;
        }
        AppDialog dlg = new AppDialog(this)
                .setTitle(L.t("Prova ", "Test ") + name)
                .setMessage(L.t("Controllo in corso… la striscia dovrebbe diventare rossa, poi verde, poi lampeggiare blu/rossa.", "Checking… the light should turn red, then green, then flash blue/red."))
                .setPositiveButton("OK", null)
                .show();
        new Thread(() -> {
            String rep = YeelightLink.test(ip);
            ui.post(() -> dlg.setMessage(rep));
        }).start();
    }

    private void chooseDeviceEffect(String key, String name) {
        String[] items = new String[DirectEffects.NAMES.length + 1];
        items[0] = L.t("Come gli altri", "Same as the others");
        System.arraycopy(DirectEffects.NAMES, 0, items, 1, DirectEffects.NAMES.length);
        new AppDialog(this)
                .setTitle(L.t("Effetto per ", "Effect for ") + name)
                .setItems(items, (d, which) -> {
                    if (which == 0) Tuning.deviceEffect.remove(key);
                    else Tuning.deviceEffect.put(key, which - 1);
                    saveDeviceSettings();
                    renderDevices();
                })
                .show();
    }

    /**
     * Joined strip: the lights are tapped in the order the effect should travel through them (e.g. strip,
     * lamp, strip), then the app renders one effect on all of them as if they were one long strip.
     */
    private void editChain() {
        if (devices.size() < 2) {
            toast(L.t("Servono almeno due luci", "You need at least two lights"));
            return;
        }
        List<String> picked = new ArrayList<>();
        for (String k : Tuning.chain) if (devices.containsKey(k)) picked.add(k);
        LinearLayout list = new LinearLayout(this);
        list.setOrientation(LinearLayout.VERTICAL);
        list.setPadding(dp(20), dp(4), dp(20), dp(4));
        Runnable[] fill = new Runnable[1];
        fill[0] = () -> {
            list.removeAllViews();
            for (String key : devices.keySet()) {
                int at = picked.indexOf(key);
                String[] info = devices.get(key).split("\\|", -1);
                String size = ColorLight.isColorKey(key) ? L.t("lampada", "lamp")
                        : Tuning.ledCount.containsKey(key) ? Tuning.ledCount.get(key) + " LED"
                        : info.length > 1 && !info[1].isEmpty() && !info[1].equals("0") ? info[1] + " LED" : "WLED";
                String sub = (at >= 0 ? L.t("Posizione ", "Position ") + (at + 1) + " · " : L.t("Non unita · ", "Not joined · ")) + size;
                list.addView(deviceRow(at >= 0 ? Ui.Icon.CHAIN : Ui.Icon.PLUS, at >= 0, displayName(key), sub, true, v -> {
                    if (!picked.remove(key)) picked.add(key);
                    fill[0].run();
                }));
            }
        };
        fill[0].run();
        android.widget.ScrollView sv = new android.widget.ScrollView(this);
        sv.addView(list);
        new AppDialog(this)
                .setTitle(L.t("Unica striscia", "One joined strip"))
                .setMessage(L.t("Tocca le luci nell'ordine in cui l'effetto deve passare: per esempio striscia del divano, lampada, striscia della TV. ",
                        "Tap the lights in the order the effect should travel through them: for example sofa strip, lamp, TV strip. ")
                        + L.t("Meteore, Scroll e gli altri effetti scorrono da una luce all'altra invece di ripetersi uguali. Vale l'effetto della prima luce; una lampada conta come un pezzo corto di striscia.",
                        "Meteor, Scroll and the other effects run from one light into the next instead of repeating. The first light's effect is used; a lamp counts as a short piece of strip."))
                .setView(sv)
                .setPositiveButton(L.t("Salva", "Save"), (d, w) -> {
                    Tuning.chain.clear();
                    if (picked.size() >= 2) Tuning.chain.addAll(picked);
                    else if (!picked.isEmpty()) toast(L.t("Servono almeno due luci: nessuna unione", "At least two lights are needed: nothing joined"));
                    saveDeviceSettings();
                    renderDevices();
                })
                .setNeutralButton(L.t("Separa tutte", "Split all"), (d, w) -> {
                    Tuning.chain.clear();
                    saveDeviceSettings();
                    renderDevices();
                })
                .setNegativeButton(L.t("Annulla", "Cancel"), null)
                .show();
    }

    private void confirmRemove(String ip, String name) {
        new AppDialog(this)
                .setTitle(L.t("Togliere ", "Remove ") + name + "?")
                .setPositiveButton(L.t("Togli", "Remove"), (d, w) -> {
                    devices.remove(ip);
                    Tuning.disabled.remove(ip);
                    Tuning.flipped.remove(ip);
                    Tuning.ledCount.remove(ip);
                    Tuning.matrixWidth.remove(ip);
                    customNames.remove(ip);
                    prefs.edit().putString("dev_names", customNames.toString()).apply();
                    Tuning.deviceEffect.remove(ip);
                    Tuning.deviceBrightness.remove(ip);
                    Tuning.chain.remove(ip);
                    saveDeviceSettings();
                    saveDevices();
                    renderDevices();
                })
                .setNegativeButton(L.t("Annulla", "Cancel"), null)
                .show();
    }

    /** Reads name and LED count of every added WLED. */
    private void refreshDeviceInfo() {
        List<String> ips = new ArrayList<>(devices.keySet());
        // one thread per device: a light that is off must not hold up the others (or the WLED commands)
        for (String ip : ips) {
            if (ColorLight.isColorKey(ip)) continue;
            new Thread(() -> {
                try {
                    JSONObject info = new JSONObject(httpGet("http://" + ip + "/json/info"));
                    wledOk.add(ip);
                    String name = info.optString("name", ip);
                    int leds = info.optJSONObject("leds") != null ? info.getJSONObject("leds").optInt("count", 0) : 0;
                    ui.post(() -> {
                        if (devices.containsKey(ip)) {
                            devices.put(ip, name + "|" + leds);
                            saveDevices();
                            renderDevices();
                        }
                    });
                } catch (Exception ignored) { }
            }, "info-" + ip).start();
        }
    }

    // ---- network discovery (WLED announces itself as _wled._tcp)
    private NsdManager nsd;
    private NsdManager.DiscoveryListener discovery, hueDiscovery;
    private final ArrayDeque<NsdServiceInfo> toResolve = new ArrayDeque<>();
    private boolean resolving;

    private void discover() {
        if (nsd == null) nsd = (NsdManager) getSystemService(Context.NSD_SERVICE);
        stopDiscovery();
        toast(L.t("Cerco le luci in rete…", "Searching for lights…"));
        discovery = new NsdManager.DiscoveryListener() {
            @Override public void onStartDiscoveryFailed(String t, int e) { toast(L.t("Ricerca non riuscita (", "Search failed (") + e + ")"); }
            @Override public void onStopDiscoveryFailed(String t, int e) { }
            @Override public void onDiscoveryStarted(String t) { }
            @Override public void onDiscoveryStopped(String t) { }
            @Override public void onServiceLost(NsdServiceInfo s) { }
            @Override public void onServiceFound(NsdServiceInfo s) {
                ui.post(() -> { toResolve.add(s); resolveNext(); });
            }
        };
        try {
            nsd.discoverServices("_wled._tcp", NsdManager.PROTOCOL_DNS_SD, discovery);
        } catch (Exception e) {
            toast(L.t("Ricerca non riuscita: ", "Search failed: ") + e.getMessage());
        }
        try {
            hueDiscovery = new NsdManager.DiscoveryListener() {
                @Override public void onStartDiscoveryFailed(String t, int e) { }
                @Override public void onStopDiscoveryFailed(String t, int e) { }
                @Override public void onDiscoveryStarted(String t) { }
                @Override public void onDiscoveryStopped(String t) { }
                @Override public void onServiceLost(NsdServiceInfo s) { }
                @Override public void onServiceFound(NsdServiceInfo s) {
                    ui.post(() -> { toResolve.add(s); resolveNext(); });
                }
            };
            nsd.discoverServices("_hue._tcp", NsdManager.PROTOCOL_DNS_SD, hueDiscovery);
        } catch (Exception ignored) { }
        new Thread(() -> {
            Map<String, String> yee = YeelightLink.discover(4000);
            ui.post(() -> {
                for (Map.Entry<String, String> e : yee.entrySet()) discovered.put("y:" + e.getKey(), e.getValue());
                renderDevices();
            });
        }).start();
        new Thread(() -> {
            Map<String, String> gov = GoveeLink.discover(4000);
            ui.post(() -> {
                for (Map.Entry<String, String> e : gov.entrySet()) discovered.put("g:" + e.getKey(), e.getValue());
                renderDevices();
            });
        }).start();
        ui.postDelayed(() -> {
            stopDiscovery();
            if (discovered.isEmpty()) toast(L.t("Nessuna luce trovata. Puoi aggiungerla con l'IP.", "No lights found. You can add one by IP."));
        }, 10000);
    }

    private void stopDiscovery() {
        if (nsd != null && discovery != null) {
            try { nsd.stopServiceDiscovery(discovery); } catch (Exception ignored) { }
        }
        discovery = null;
        if (nsd != null && hueDiscovery != null) {
            try { nsd.stopServiceDiscovery(hueDiscovery); } catch (Exception ignored) { }
        }
        hueDiscovery = null;
    }

    @SuppressWarnings("deprecation")
    private void resolveNext() {
        if (resolving || toResolve.isEmpty()) return;
        resolving = true;
        NsdServiceInfo s = toResolve.poll();
        nsd.resolveService(s, new NsdManager.ResolveListener() {
            @Override public void onResolveFailed(NsdServiceInfo i, int e) {
                ui.post(() -> { resolving = false; resolveNext(); });
            }
            @Override public void onServiceResolved(NsdServiceInfo i) {
                String ip = i.getHost() != null ? i.getHost().getHostAddress() : null;
                String name = i.getServiceName();
                boolean hue = i.getServiceType() != null && i.getServiceType().contains("_hue");
                ui.post(() -> {
                    resolving = false;
                    if (ip != null && !ip.contains(":")) {
                        if (hue) {
                            if (HueLink.users.containsKey(ip)) { resolveNext(); return; }
                            discovered.put("hb:" + ip, name);
                        } else discovered.put(ip, name);
                        renderDevices();
                    }
                    resolveNext();
                });
            }
        });
    }

    // ================================================================ run state

    @Override
    protected void onResume() {
        super.onResume();
        ui.post(refresh);
        preview.start();
        // opened from the Quick Settings tile: start right away
        Intent it = getIntent();
        String token = it != null ? it.getStringExtra(EXTRA_AUTOSTART) : null;
        if (token != null) {
            it.removeExtra(EXTRA_AUTOSTART);
            boolean ours = token.equals(autostartToken);
            autostartToken = null;
            if (ours && !CaptureService.running) onToggle();
        }
    }

    @Override
    protected void onNewIntent(Intent intent) {
        super.onNewIntent(intent);
        setIntent(intent);
    }

    @Override
    protected void onPause() {
        super.onPause();
        ui.removeCallbacks(refresh);
        preview.stop();
    }

    @Override
    protected void onDestroy() {
        stopDiscovery();
        net.shutdown();
        super.onDestroy();
    }

    private boolean lastShownRunning = false;
    private int shownEffect = -1;
    private boolean firstRefresh = true;

    private final Runnable refresh = new Runnable() {
        @Override
        public void run() {
            boolean on = CaptureService.running;
            if (on != lastShownRunning || firstRefresh) {
                firstRefresh = false;
                lastShownRunning = on;
                homePlay.setOn(on);
                miniPlay.setOn(on);
                stageLabel.setText(on ? L.t("IN RIPRODUZIONE", "NOW PLAYING") : L.t("PRONTO", "READY"));
                ((GradientDrawable) stageDot.getBackground()).setColor(on ? 0xFF34D399 : TEXT_2);
                pulseStatusDot(on);
                renderDevices(); // device lights start or stop breathing
            }
            if (Tuning.directEffect != shownEffect) {
                // changed from outside the screen too (auto change, notification)
                shownEffect = Tuning.directEffect;
                selectEffectShown();
            }
            String s = CaptureService.status;
            String grad = Tuning.directEffect == DirectEffects.PULSE ? L.t("Colore singolo", "Single colour") : DirectEffects.GRADIENT_NAMES[Tuning.gradient];
            setStatus(on || s.startsWith(L.t("Errore", "Error")) || s.startsWith(L.t("Permesso", "Permission")) || s.startsWith(L.t("Fermato", "Stopped"))
                    ? s : grad + L.t(" · premi play per iniziare", " · tap play to start"));
            // "colours on the beat" is on: the chip blinks with the beats, so it is clear it is working
            AudioAnalyzer an = CaptureService.analyzer;
            boolean peak = on && an != null && an.lastPeak;
            if (peak && !lastPeakShown && Tuning.beatColors && Ui.animationsOn() && currentPage == PAGE_HOME) {
                beatChip.animate().cancel();
                beatChip.setScaleX(1.1f);
                beatChip.setScaleY(1.1f);
                beatChip.animate().scaleX(1f).scaleY(1f).setDuration(260).setInterpolator(Motion.EASE_OUT).start();
            }
            lastPeakShown = peak;
            // the animated views draw themselves frame by frame; make sure they are going after a pause
            homePlay.invalidate();
            miniPlay.invalidate();
            aurora.invalidate();
            ui.postDelayed(this, 50);
        }
    };

    private boolean lastPeakShown;

    private void selectEffectShown() {
        boolean onRail = false;
        for (int i = 0; i < fxRail.getChildCount(); i++) if ((int) fxRail.getChildAt(i).getTag() == Tuning.directEffect) onRail = true;
        if (!onRail) renderFxRail();
        updateEffectTiles();
        updateHueVisibility();
        updateStage(true);
        updateBeatHint();
    }

    private String shownStatus = "";
    private boolean statusFading;

    /** The line under the effect name (and in the mini player); fades when it really changes. */
    private void setStatus(String s) {
        if (s.equals(shownStatus)) return;
        String old = shownStatus;
        shownStatus = s;
        miniSub.setText(s);
        if (statusFading) return; // the fade in progress picks up the newest text at its end
        boolean bigChange = old.isEmpty() || !s.regionMatches(0, old, 0, Math.min(10, Math.min(s.length(), old.length())));
        if (!bigChange || !Ui.animationsOn()) { stageSub.setText(s); return; }
        statusFading = true;
        stageSub.animate().alpha(0f).translationY(-dp(4)).setDuration(120).withEndAction(() -> {
            stageSub.setText(shownStatus);
            stageSub.setTranslationY(dp(4));
            statusFading = false;
            stageSub.animate().alpha(1f).translationY(0).setDuration(240).setInterpolator(Motion.EASE_OUT).start();
        }).start();
    }

    private android.animation.ObjectAnimator dotPulse;

    /** The light in the header chip breathes while the app is listening (not when the phone has animations off). */
    private void pulseStatusDot(boolean on) {
        if (dotPulse != null) { dotPulse.cancel(); dotPulse = null; }
        stageDot.setScaleX(1); stageDot.setScaleY(1); stageDot.setAlpha(1);
        if (!on || !Ui.animationsOn()) return;
        dotPulse = android.animation.ObjectAnimator.ofPropertyValuesHolder(stageDot,
                android.animation.PropertyValuesHolder.ofFloat(View.SCALE_X, 1f, 1.5f),
                android.animation.PropertyValuesHolder.ofFloat(View.SCALE_Y, 1f, 1.5f),
                android.animation.PropertyValuesHolder.ofFloat(View.ALPHA, 1f, 0.45f));
        dotPulse.setDuration(650);
        dotPulse.setRepeatMode(android.animation.ValueAnimator.REVERSE);
        dotPulse.setRepeatCount(android.animation.ValueAnimator.INFINITE);
        dotPulse.start();
    }

    private void onToggle() {
        if (CaptureService.running) {
            startService(new Intent(this, CaptureService.class).setAction(CaptureService.ACTION_STOP));
            return;
        }
        if (devices.isEmpty() && Tuning.directMode) {
            toast(L.t("Aggiungi prima un dispositivo", "Add a device first"));
            return;
        }
        List<String> need = new ArrayList<>();
        need.add(Manifest.permission.RECORD_AUDIO);
        if (Build.VERSION.SDK_INT >= 33) need.add(Manifest.permission.POST_NOTIFICATIONS);
        List<String> missing = new ArrayList<>();
        for (String p : need) {
            if (checkSelfPermission(p) != PackageManager.PERMISSION_GRANTED) missing.add(p);
        }
        if (missing.isEmpty()) {
            beginCapture();
        } else {
            requestPermissions(missing.toArray(new String[0]), REQ_PERMS);
        }
    }

    @Override
    public void onRequestPermissionsResult(int requestCode, String[] permissions, int[] results) {
        if (DelayCalibrator.onPermission(this, requestCode)) return;
        if (requestCode != REQ_PERMS) return;
        if (checkSelfPermission(Manifest.permission.RECORD_AUDIO) == PackageManager.PERMISSION_GRANTED) {
            beginCapture();
        } else {
            CaptureService.status = L.t("Permesso audio negato: serve per catturare l'audio delle app", "Audio permission denied: it is needed to capture the apps' audio");
        }
    }

    /** Microphone needs no screen-capture consent; the phone's own audio does. */
    private void beginCapture() {
        if (Tuning.micMode) startService(RESULT_OK, null, true);
        else requestCapture();
    }

    private void startService(int resultCode, Intent data, boolean mic) {
        CaptureService.status = "";
        Intent svc = new Intent(this, CaptureService.class)
                .setAction(CaptureService.ACTION_START)
                .putExtra(CaptureService.EXTRA_CODE, resultCode)
                .putExtra(CaptureService.EXTRA_MIC, mic)
                .putExtra(CaptureService.EXTRA_TARGETS, String.join(",", devices.keySet()))
                .putExtra(CaptureService.EXTRA_MULTICAST, devices.isEmpty());
        if (data != null) svc.putExtra(CaptureService.EXTRA_DATA, data);
        startForegroundService(svc);
    }

    private void requestCapture() {
        MediaProjectionManager mpm = (MediaProjectionManager) getSystemService(Context.MEDIA_PROJECTION_SERVICE);
        Intent i = Build.VERSION.SDK_INT >= 34
                ? mpm.createScreenCaptureIntent(MediaProjectionConfig.createConfigForDefaultDisplay())
                : mpm.createScreenCaptureIntent();
        startActivityForResult(i, REQ_CAPTURE);
    }

    @Override
    protected void onActivityResult(int requestCode, int resultCode, Intent data) {
        if (requestCode != REQ_CAPTURE) return;
        if (resultCode != RESULT_OK || data == null) {
            CaptureService.status = L.t("Permesso di cattura negato", "Permission to capture denied");
            return;
        }
        startService(resultCode, data, false);
    }

    // ================================================================ WLED JSON API

    private Spinner fxSpinner;
    private final List<Integer> fxIds = new ArrayList<>();
    private int shownFx = -1;
    private final Map<String, Runnable> pendingSends = new HashMap<>();

    private void loadEffects() {
        List<String> hosts = wledHosts();
        if (hosts.isEmpty()) { toast(L.t("Nessun WLED raggiungibile", "No WLED reachable")); return; }
        String host = hosts.get(0);
        net.execute(() -> {
            try {
                JSONArray names = new JSONArray(httpGet("http://" + host + "/json/eff"));
                JSONArray data = new JSONArray(httpGet("http://" + host + "/json/fxdata"));
                JSONObject state = new JSONObject(httpGet("http://" + host + "/json/state"));
                JSONObject info = new JSONObject(httpGet("http://" + host + "/json/info"));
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
                final int cur = currentFx;
                ui.post(() -> {
                    fxIds.clear();
                    fxIds.addAll(ids);
                    int idx = ids.indexOf(cur);
                    shownFx = idx >= 0 ? cur : (ids.isEmpty() ? -1 : ids.get(0));
                    fxSpinner.setAdapter(new ArrayAdapter<>(this, android.R.layout.simple_spinner_dropdown_item, labels));
                    if (idx >= 0) fxSpinner.setSelection(idx);
                    toast(ids.size() + L.t(" effetti audio trovati", " audio effects found"));
                });
            } catch (Exception e) {
                toast(L.t("WLED non raggiungibile: ", "WLED not reachable: ") + e.getMessage());
            }
        });
    }

    /** Devices that answered WLED's JSON API (Yeelight, word clock and ESPHome are skipped). */
    private final java.util.Set<String> wledOk = java.util.concurrent.ConcurrentHashMap.newKeySet();

    private List<String> wledHosts() {
        List<String> out = new ArrayList<>();
        for (String k : devices.keySet()) if (wledOk.contains(k)) out.add(k);
        return out;
    }

    /** Sends a state change to every WLED. "seg" as an object applies to all selected segments. */
    private void sendWled(String json) {
        List<String> hosts = wledHosts();
        if (hosts.isEmpty()) { toast(L.t("Nessun WLED raggiungibile", "No WLED reachable")); return; }
        net.execute(() -> {
            for (String h : hosts) {
                try {
                    httpPost("http://" + h + "/json/state", json);
                } catch (Exception e) {
                    toast(L.t("Errore con ", "Error with ") + h + ": " + e.getMessage());
                }
            }
        });
    }

    /** Slider moves fire many events: only send the last value after 150 ms of quiet. */
    private void sendWledDebounced(String json) {
        String key = json.substring(0, Math.min(json.length(), 12));
        Runnable old = pendingSends.remove(key);
        if (old != null) ui.removeCallbacks(old);
        Runnable r = () -> { pendingSends.remove(key); sendWled(json); };
        pendingSends.put(key, r);
        ui.postDelayed(r, 150);
    }

    private static String httpGet(String url) throws Exception {
        HttpURLConnection c = (HttpURLConnection) new URL(url).openConnection();
        c.setConnectTimeout(3000);
        c.setReadTimeout(5000);
        try (InputStream in = c.getInputStream()) {
            ByteArrayOutputStream out = new ByteArrayOutputStream();
            byte[] buf = new byte[8192];
            int n;
            while ((n = in.read(buf)) > 0) out.write(buf, 0, n);
            return out.toString("UTF-8");
        } finally {
            c.disconnect();
        }
    }

    private static void httpPost(String url, String json) throws Exception {
        HttpURLConnection c = (HttpURLConnection) new URL(url).openConnection();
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

    // ================================================================ UI helpers

    interface IntFormat { String format(int v); }
    interface IntChange { void changed(int v); }
    interface BoolChange { void changed(boolean on); }

    private TextView text(String s, float sp, int color, boolean bold) {
        TextView t = new TextView(this);
        t.setText(s);
        t.setTextSize(sp);
        t.setTextColor(color);
        if (bold) t.setTypeface(Typeface.create("sans-serif-medium", Typeface.NORMAL));
        return t;
    }

    private TextView sectionTitle(String s) {
        TextView t = text(s, 18, TEXT, true);
        t.setPadding(0, 0, 0, dp(12));
        // a short violet-pink bar in front of each section name
        GradientDrawable mark = new GradientDrawable(GradientDrawable.Orientation.TOP_BOTTOM, new int[]{ACCENT, ACCENT_2});
        mark.setCornerRadius(dp(2));
        mark.setBounds(0, 0, dp(4), dp(18));
        t.setCompoundDrawablesRelative(mark, null, null, null);
        t.setCompoundDrawablePadding(dp(10));
        return t;
    }

    private TextView subTitle(String s) {
        TextView t = text(s.toUpperCase(), 12, ACCENT, true);
        t.setLetterSpacing(0.08f);
        t.setPadding(0, dp(18), 0, dp(4));
        return t;
    }

    private LinearLayout card() {
        LinearLayout c = new LinearLayout(this);
        c.setOrientation(LinearLayout.VERTICAL);
        c.setPadding(dp(18), dp(18), dp(18), dp(18));
        // frosted glass: the coloured lights behind shine through a little
        GradientDrawable d = new GradientDrawable(GradientDrawable.Orientation.TOP_BOTTOM, new int[]{0xD01B1E29, 0xE0141720});
        d.setCornerRadius(dp(26));
        d.setStroke(dp(1), 0x1CFFFFFF);
        c.setBackground(d);
        return c;
    }

    private LinearLayout.LayoutParams cardParams() {
        LinearLayout.LayoutParams lp = matchWrap();
        lp.bottomMargin = dp(14);
        return lp;
    }

    private LinearLayout row() {
        LinearLayout r = new LinearLayout(this);
        r.setOrientation(LinearLayout.HORIZONTAL);
        return r;
    }

    private View space(int w) {
        View v = new View(this);
        v.setLayoutParams(new LinearLayout.LayoutParams(w, 1));
        return v;
    }

    private LinearLayout.LayoutParams matchWrap() {
        return new LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT);
    }

    private LinearLayout.LayoutParams weight() {
        return new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1);
    }

    private TextView pill(String label, boolean primary, View.OnClickListener click) {
        TextView b = text(label, 14, primary ? Color.WHITE : TEXT, true);
        b.setGravity(Gravity.CENTER);
        b.setPadding(dp(16), dp(12), dp(16), dp(12));
        GradientDrawable d = primary
                ? new GradientDrawable(GradientDrawable.Orientation.LEFT_RIGHT, new int[]{ACCENT, ACCENT_2})
                : new GradientDrawable();
        if (!primary) { d.setColor(CARD_2); d.setStroke(dp(1), 0x14FFFFFF); }
        d.setCornerRadius(dp(16));
        b.setBackground(Motion.ripple(d));
        b.setOnClickListener(click);
        Motion.press(b);
        return b;
    }

    /** A labelled slider row (label left, value right, animated slider below). */
    private Ui.Slider slider(LinearLayout parent, String name, int min, int max, int value, IntFormat fmt, IntChange onChange) {
        LinearLayout head = row();
        head.setPadding(dp(2), dp(14), dp(2), 0);
        TextView label = text(name, 14.5f, TEXT, true);
        TextView val = text("", 13.5f, TEXT_2, true);
        head.addView(label, weight());
        head.addView(val);
        Ui.Slider bar = new Ui.Slider(this, min, max, value);
        bar.format = fmt::format;
        val.setText(fmt.format(bar.getValue()));
        bar.listener = (v, user) -> {
            val.setText(fmt.format(v));
            if (user) onChange.changed(v);
        };
        parent.addView(head, matchWrap());
        parent.addView(bar, matchWrap());
        return bar;
    }

    private Ui.Toggle toggleRow(LinearLayout parent, String name, boolean value, BoolChange onChange) {
        return toggleRow(parent, name, null, value, onChange);
    }

    /** A setting with a switch; the whole row can be tapped. */
    private Ui.Toggle toggleRow(LinearLayout parent, String name, String sub, boolean value, BoolChange onChange) {
        LinearLayout r = row();
        r.setGravity(Gravity.CENTER_VERTICAL);
        r.setPadding(dp(2), dp(12), 0, dp(10));
        LinearLayout t = new LinearLayout(this);
        t.setOrientation(LinearLayout.VERTICAL);
        t.addView(text(name, 14.5f, TEXT, true));
        if (sub != null) t.addView(text(sub, 12, TEXT_2, false));
        t.setPadding(0, 0, dp(12), 0);
        r.addView(t, weight());
        Ui.Toggle sw = new Ui.Toggle(this, value);
        sw.setContentDescription(name);
        sw.listener = onChange::changed;
        r.addView(sw);
        r.setOnClickListener(v -> sw.performClick());
        parent.addView(r, matchWrap());
        return sw;
    }

    private void save(String key, int value) {
        prefs.edit().putInt(key, value).apply();
    }

    private void saveBool(String key, boolean value) {
        prefs.edit().putBoolean(key, value).apply();
    }

    private static String signedDb(int db) {
        return (db > 0 ? "+" : "") + db + " dB";
    }

    private void toast(String msg) {
        ui.post(() -> Toast.makeText(this, msg, Toast.LENGTH_SHORT).show());
    }

    private int dp(int v) {
        return Math.round(v * getResources().getDisplayMetrics().density);
    }
}

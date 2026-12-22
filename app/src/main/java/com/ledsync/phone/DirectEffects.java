// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 LedSync contributors
package com.ledsync.phone;

import java.util.Random;

/**
 * Effects computed on the phone and streamed to WLED as raw pixel colours.
 * Several are re-implementations of LedFx's classic effects (Energy, Scroll, Wavelength,
 * Bands, Power, Rain, Magnitude, Melt, Pitch Spectrum), following the same ideas: a
 * normalised log-frequency "melbank", lows/mids/highs levels, gradients, mirror and blur.
 * Pure Java, testable on a desktop JVM.
 *
 * The LedFx-based effects are adapted from LedFx (https://github.com/LedFx/LedFx),
 * Copyright (C) the LedFx developers, licensed under the GNU GPL v3. See NOTICE.md.
 */
public final class DirectEffects {
    public static final String[] NAMES = {
            L.t("Pulsazione bassi", "Bass pulse"),
            "Energy",
            "Scroll",
            "Wavelength",
            "Bands",
            "Power",
            "Rain",
            "Magnitude",
            L.t("Strobo sul battito", "Beat strobe"),
            "Melt",
            "Pitch Spectrum",
            "VU meter",
            L.t("Spettro (16 bande)", "Spectrum (16 bands)"),
            "Equalizer",
            "Blocks",
            "Blade Power",
            "Energy 2",
            L.t("Fuoco", "Fire"),
            "Lava lamp",
            "Marching",
            "Water",
            "Real Strobe",
            "Bar",
            "Scan",
            "Hierarchy",
            "Crawler",
            "BPM Flash",
            "BPM Chase",
            L.t("Fuochi d'artificio", "Fireworks"),
            L.t("Meteore", "Meteors"),
            L.t("Onde sul battito", "Beat ripples"),
            L.t("Cielo stellato", "Starry sky"),
            L.t("Respiro", "Breathe"),
            L.t("Battito cardiaco", "Heartbeat"),
            L.t("Caleidoscopio", "Kaleidoscope"),
            "BPM Sweep",
            L.t("Parole a tempo", "Words on the beat"),
            L.t("Aurora boreale", "Northern lights"),
            L.t("Palline rimbalzanti", "Bouncing balls"),
            L.t("Psichedelico", "Psychedelic"),
            L.t("Fulmini", "Lightning"),
            L.t("Coriandoli", "Confetti"),
            L.t("Onde del mare", "Ocean waves"),
            L.t("Elica DNA", "DNA helix"),
            "Tunnel",
    };
    public static final String[] DESCRIPTIONS = {
            L.t("Tutta la luce batte con la cassa", "All lights hit with the kick"),
            L.t("Barre di bassi, medi e alti", "Bars for lows, mids and highs"),
            L.t("Colori che scorrono via", "Colours flowing away"),
            L.t("Lo spettro col gradiente", "The spectrum in your gradient"),
            L.t("Sei barre di frequenze", "Six frequency bars"),
            L.t("Gradiente, bassi e scintille", "Gradient, bass and sparks"),
            L.t("Gocce di colore sui colpi", "Colour drops on the hits"),
            L.t("Il gradiente pulsa coi bassi", "The gradient pulses with the bass"),
            L.t("Flash a tempo di musica", "Flashes in time with the music"),
            L.t("Onde liquide, rilassante", "Liquid waves, relaxing"),
            L.t("Il colore segue la nota", "The colour follows the note"),
            L.t("Livello del volume", "Volume level"),
            L.t("Sedici bande arcobaleno", "Sixteen rainbow bands"),
            L.t("Barre di frequenze col gradiente", "Frequency bars in your gradient"),
            L.t("Blocchi che si accendono", "Blocks lighting up"),
            L.t("Barra arcobaleno sui bassi", "Rainbow bar on the bass"),
            L.t("Onde morbide coi bassi", "Soft waves with the bass"),
            L.t("Fiamme che crescono coi bassi", "Flames growing with the bass"),
            L.t("Bolle di colore lente", "Slow colour bubbles"),
            L.t("Colori in marcia a tempo", "Colours marching in time"),
            L.t("Increspature d'acqua", "Water ripples"),
            L.t("Flash colorati e lampi bianchi", "Colour flashes and white sparks"),
            L.t("Barra che rimbalza sul battito", "A bar bouncing on the beat"),
            L.t("Luce che corre coi bassi", "Light running with the bass"),
            L.t("Colore della parte più forte", "Colour of the loudest part"),
            L.t("Colori che strisciano", "Crawling colours"),
            L.t("Flash esatti sul tempo", "Flashes locked to the tempo"),
            L.t("Luce che salta a ogni battito", "Light jumping on every beat"),
            L.t("Razzi che esplodono sui colpi", "Rockets bursting on the hits"),
            L.t("Comete che sfrecciano sui colpi", "Comets shooting on the hits"),
            L.t("Un'onda parte a ogni battito", "A wave starts on every beat"),
            L.t("Stelle che brillano con gli alti", "Stars twinkling with the highs"),
            L.t("Luce calma che segue il volume", "Calm light following the volume"),
            L.t("Doppio colpo, come un cuore", "Double pulse, like a heart"),
            L.t("Colori che girano e cambiano verso", "Colours spinning and turning around"),
            L.t("Luce che attraversa tutto a tempo", "Light sweeping across in time"),
            L.t("Le parole dell'orologio a ritmo", "The clock's words light up in time"),
            L.t("Tende di luce che ondeggiano piano", "Curtains of light swaying slowly"),
            L.t("Palline lanciate in alto dai bassi", "Balls kicked up by the bass"),
            L.t("Colori liquidi che si mescolano", "Liquid colours blending"),
            L.t("Saette sui colpi più forti", "Bolts on the hardest hits"),
            L.t("Puntini colorati a ogni colpo", "Colour dots on every hit"),
            L.t("Onde calme, schiuma sui bassi", "Calm waves, foam on the bass"),
            L.t("Due fili che girano a tempo", "Two strands twisting in time"),
            L.t("Anelli che corrono fuori a tempo", "Rings rushing outwards in time"),
    };

    /** Effects shown on the main screen; all the others are under "Altri effetti". */
    public static final int[] MAIN_EFFECTS = {0, 1, 5, 2, 17, 6};
    /** Groups for the "Altri effetti" screen. */
    public static final String[] CATEGORY_NAMES = {L.t("Bassi e ritmo", "Bass and rhythm"), L.t("Classici LedFx", "LedFx classics"), L.t("Frequenze", "Frequencies"), L.t("Atmosfera", "Ambience")};
    public static final int[][] CATEGORIES = {
            {0, 26, 27, 35, 44, 38, 40, 41, 36, 33, 15, 8, 21, 22, 7, 24},
            {1, 2, 3, 5, 6, 10, 20},
            {4, 13, 14, 12, 11},
            {37, 39, 42, 43, 28, 29, 30, 34, 31, 32, 9, 16, 17, 18, 19, 25},
    };
    public static final int PULSE = 0, ENERGY = 1, SCROLL = 2, WAVELENGTH = 3, BANDS = 4, POWER = 5,
            RAIN = 6, MAGNITUDE = 7, STROBE = 8, MELT = 9, PITCH = 10, VU = 11, SPECTRUM = 12,
            EQUALIZER = 13, BLOCKS = 14, BLADE = 15, ENERGY2 = 16, FIRE = 17, LAVA = 18, MARCHING = 19,
            WATER = 20, REAL_STROBE = 21, BAR = 22, SCAN = 23, HIERARCHY = 24, CRAWLER = 25,
            BPM_FLASH = 26, BPM_CHASE = 27, FIREWORKS = 28, METEOR = 29, RIPPLE = 30, TWINKLE = 31,
            BREATHE = 32, HEARTBEAT = 33, KALEIDO = 34, BPM_SWEEP = 35, WORDS = 36,
            AURORA = 37, BALLS = 38, PLASMA = 39, LIGHTNING = 40, CONFETTI = 41, OCEAN = 42, DNA = 43, TUNNEL = 44;

    public static final String[] GRADIENT_NAMES = {
            L.t("RGB classico", "Classic RGB"), L.t("Arcobaleno", "Rainbow"), "Dancefloor", "Plasma", L.t("Oceano", "Ocean"), L.t("Tramonto", "Sunset"), L.t("Fuoco", "Fire"), L.t("Foresta", "Forest"), "Aurora",
            "Neon", "Cyberpunk", "Vaporwave", L.t("Galassia", "Galaxy"), L.t("Ghiaccio", "Ice"), L.t("Tropicale", "Tropical"),
            L.t("Pastello", "Pastel"), L.t("Ciliegio", "Cherry blossom"), L.t("Natale", "Christmas"), L.t("Italia", "Italy"),
    };
    static final int[][] GRADIENTS = {
            {0xFF0000, 0x00FF00, 0x0000FF},
            {0xFF0000, 0xFFFF00, 0x00FF00, 0x00FFFF, 0x0000FF, 0xFF00FF},
            {0xFF0000, 0xFF0080, 0x0000FF},
            {0x0000FF, 0x8000FF, 0xFF0080, 0xFF8000},
            {0x000080, 0x0060FF, 0x00FFFF},
            {0xFF4000, 0xFF0060, 0x8000FF},
            {0xFF0000, 0xFF6000, 0xFFD000},
            {0x00FF40, 0xA0FF00, 0xFFFF00},
            {0x00FF80, 0x0080FF, 0x8000FF},
            {0xFF00FF, 0x8000FF, 0x00FFFF},
            {0xFF0080, 0xFFE000, 0x00F0FF},
            {0xFF71CE, 0xB967FF, 0x01CDFE, 0x05FFA1},
            {0x2000A0, 0x8000FF, 0xFF0080, 0xFF90D0},
            {0xFFFFFF, 0x80E0FF, 0x0080FF, 0x0020A0},
            {0xFF6000, 0xFF0060, 0x00E0C0},
            {0xFF8080, 0xFFE080, 0x80FFA0, 0x80C0FF, 0xD080FF},
            {0xFF3080, 0xFFB0D8, 0xFF60A0},
            // repeated stops keep the colours apart: red to green would otherwise pass through brown
            {0xFF0000, 0xFF0000, 0x00FF20, 0x00FF20, 0xFFB000, 0xFFB000},
            {0x00C040, 0x00C040, 0xE0E0E0, 0xE0E0E0, 0xFF0000, 0xFF0000},
    };

    private static final int MEL_BINS = 32;
    private static final double MEL_MIN_HZ = 40, MEL_MAX_HZ = 12000;
    private static final double FLOOR_DB = -65;     // quieter than this is silence
    private static final double REF_MIN_DB = -50;
    private static final double REF_FALL_DB = 0.04; // peak reference falls 2 dB/s at 50 fps

    // ---- audio features
    private double refBass = REF_MIN_DB, refMid = REF_MIN_DB, refHigh = REF_MIN_DB, refVol = REF_MIN_DB, refMel = REF_MIN_DB;
    private final double[] refBand = new double[16];
    private double bass, mid, high, vol;      // 0..1, smoothed
    private double prevHigh, prevMid;
    private final double[] spec = new double[16];
    private final double[] mel = new double[MEL_BINS];
    private final double[] melDb = new double[MEL_BINS];
    private final double[] refMelBin = new double[MEL_BINS];
    private int[] melLo, melHi;
    private double majorPeakHz;
    private boolean beat, onset, silent = true;
    private int beatCount;

    // ---- effect state
    private final Random rnd = new Random();
    private float[] work = new float[0], filt = new float[0], scroll = new float[0], sparks = new float[0],
            bassBar = new float[0], pitch = new float[0];
    private int[] dropAge = new int[0];
    private float[] dropColor = new float[0];
    private final double[] rainFilt = new double[3];
    private double rollOffset, strobe, meltTime, bassSlow;
    // tempo: beat clock from the analyser's BeatTracker, and the colour shift that steps on each beat
    private boolean bpmTick, bpmSure;
    private long bpmIndex;
    private double bpmPhase, colorShift, colorShiftTarget;
    private int beatCooldown;
    private long frame, lastBeatFrame;
    private double beatInterval = 25, barColor, animTime, scanPos = 0, bladeLen;
    private int barPhase, scanDir = 1;
    private float[] heat = new float[0], blade = new float[0], realBass = new float[0], realFlash = new float[0];
    private double[] waterA = new double[0], waterB = new double[0];
    private int[] hierColor = {0, 0, 0};
    private double hierPower;
    private long lastLowFrame = -1000, lastMidFrame = -1000;

    /** Smoothed 0..1 levels, for tests and UI. */
    public double bass() { return bass; }
    public double mid() { return mid; }
    public double high() { return high; }
    public double volume() { return vol; }

    public DirectEffects() {
        java.util.Arrays.fill(refBand, REF_MIN_DB);
        java.util.Arrays.fill(refMelBin, REF_MIN_DB);
    }

    // ================================================================== audio analysis

    /** Updates all levels from the analyzer's latest frame. Call once per audio frame. */
    public void update(AudioAnalyzer a) {
        double[] db = a.lastBandDb;
        silent = a.lastSilent;
        double bDb = sumDb(db, 0, 3), mDb = sumDb(db, 4, 9), hDb = sumDb(db, 10, 15);
        refBass = track(refBass, bDb);
        refMid = track(refMid, mDb);
        refHigh = track(refHigh, hDb);
        refVol = track(refVol, a.lastVolDb);

        prevHigh = high;
        prevMid = mid;
        // balance first, then the user's bass/mid/treble sliders, so the sliders still have an effect
        bass = smooth(bass, silent ? 0 : gain(balance(0, level(bDb, refBass, 0)), Tuning.bassDb));
        mid = smooth(mid, silent ? 0 : gain(balance(1, level(mDb, refMid, 0)), Tuning.midDb));
        high = smooth(high, silent ? 0 : gain(balance(2, level(hDb, refHigh, 0)), Tuning.trebleDb));
        vol = smooth(vol, silent ? 0 : level(a.lastVolDb, refVol, 0));
        for (int b = 0; b < 16; b++) {
            refBand[b] = track(refBand[b], db[b]);
            spec[b] = smooth(spec[b], silent ? 0 : level(db[b], refBand[b], gainFor(BAND_CENTER_HZ[b])));
        }

        // log-spaced "melbank", normalised against one shared peak so loud and quiet ranges keep
        // their balance; +2.5 dB/octave tilt because music has far more energy in the bass
        if (melLo == null) buildMel(a.binHz, a.lastPower.length);
        double maxDb = -200;
        for (int m = 0; m < MEL_BINS; m++) {
            double p = 0;
            for (int k = melLo[m]; k <= melHi[m]; k++) p += a.lastPower[k];
            double centre = MEL_MIN_HZ * Math.pow(MEL_MAX_HZ / MEL_MIN_HZ, (m + 0.5) / MEL_BINS);
            melDb[m] = 10 * Math.log10(p * 16.0 / ((double) AudioAnalyzer.FFT_SIZE * AudioAnalyzer.FFT_SIZE) + 1e-14)
                    + 2.5 * log2(centre / 100.0);
            maxDb = Math.max(maxDb, melDb[m]);
        }
        refMel = track(refMel, maxDb);
        for (int m = 0; m < MEL_BINS; m++) {
            double centre = MEL_MIN_HZ * Math.pow(MEL_MAX_HZ / MEL_MIN_HZ, (m + 0.5) / MEL_BINS);
            // each bin against its own recent peak, but never boosted more than 15 dB above the loudest
            refMelBin[m] = track(refMelBin[m], melDb[m]);
            double ref = Math.max(refMelBin[m], refMel - 15);
            mel[m] = smooth(mel[m], silent ? 0 : level(melDb[m], ref, gainFor(centre), 0.75));
        }

        majorPeakHz = a.lastMajorPeakHz;
        beat = a.lastPeak;
        if (beat) {
            beatCount++;
            long gap = frame - lastBeatFrame;
            if (gap >= 15 && gap <= 75) beatInterval += (gap - beatInterval) * 0.3; // 0.3-1.5 s at 50 fps
            lastBeatFrame = frame;
            barPhase = 1 - barPhase;
            if (barPhase == 0) barColor = (barColor + 0.15) % 1.0;
        }
        onset = beat || (high - prevHigh > 0.3) || (mid - prevMid > 0.35);

        BeatTracker bt = a.beats;
        bpmSure = bt.confident() && !silent;
        bpmTick = bpmSure && bt.tick;
        bpmIndex = bt.beatIndex;
        bpmPhase = bt.phase;
        // "colours on the beat": the gradient steps forward on every beat (the tempo clock when it is sure,
        // otherwise the bass hits) and glides there in ~100 ms
        if (beatCooldown > 0) beatCooldown--;
        boolean step = bpmSure ? bpmTick : (beat && beatCooldown == 0);
        if (Tuning.beatColors && step) {
            colorShiftTarget += 1.0 / 6;
            beatCooldown = 12;
        }
        colorShift += (colorShiftTarget - colorShift) * 0.35;
        if (colorShiftTarget > 1000) { colorShiftTarget -= 1000; colorShift -= 1000; }
        updateDrop(a.drops);
    }

    /** Tempo-locked flash: the whole strip lights on every beat and fades over the beat; first beat of 4 brighter. */
    private void bpmFlash(int len) {
        double ph = bpmSure ? bpmPhase : Math.min(1, (frame - lastBeatFrame) / Math.max(10, beatInterval));
        long idx = bpmSure ? bpmIndex : beatCount;
        boolean down = idx % 4 == 0;
        double v = Math.pow(1 - ph, 1.6) * (down ? 1.0 : 0.75) * Math.min(1, presence() * 3);
        int[] c = gradient((idx % 8) / 8.0);
        float wr = down ? (float) (0.35 * (1 - ph)) : 0;   // a touch of white on the bar's first beat
        for (int i = 0; i < len; i++)
            set(work, i, (float) ((c[0] + (255 - c[0]) * wr) * v), (float) ((c[1] + (255 - c[1]) * wr) * v), (float) ((c[2] + (255 - c[2]) * wr) * v));
    }

    /** Tempo-locked chase: four segments, one per beat of the bar, the lit one fading out over the beat. */
    private void bpmChase(int len) {
        double ph = bpmSure ? bpmPhase : Math.min(1, (frame - lastBeatFrame) / Math.max(10, beatInterval));
        long idx = bpmSure ? bpmIndex : beatCount;
        int seg = (int) (idx % 4);
        int prev = (seg + 3) % 4;
        double pres = Math.min(1, presence() * 3);
        int[] c = gradient(((idx / 4) % 6) / 6.0);
        for (int i = 0; i < len; i++) {
            int sgm = Math.min(3, i * 4 / Math.max(1, len));
            double v = sgm == seg ? 1 - 0.6 * ph : (sgm == prev ? 0.4 * (1 - ph) : 0);
            v *= pres;
            set(work, i, (float) (c[0] * v), (float) (c[1] * v), (float) (c[2] * v));
        }
    }

    // ---------------------------------------------------------------- build-up and drop (on top of any effect)

    private float[] dropHold = new float[0];
    private boolean dropHoldValid;
    private double dropDim, dropFollow = 1, dropFlash;
    private int dropSeen, dropBeats, liftSeen = -1;
    /** True on the frame the analyser found a drop or a comeback (see DropDetector.lifts). */
    private boolean liftNow;

    /** Follows the analyser's DropDetector: how calm the lights are during a build-up, and the flashes on the drop. */
    private void updateDrop(DropDetector d) {
        double p = d.state == DropDetector.BUILD && !silent ? d.progress : 0;
        // the further the build-up, the slower and dimmer the lights: the drop then hits harder
        dropDim = 1 - 0.55 * p;
        dropFollow = 1 - 0.9 * p;
        dropFlash *= 0.78;
        if (d.count != dropSeen) {          // the drop: full white
            dropSeen = d.count;
            dropFlash = 1;
            dropBeats = 0;
        } else if (d.state == DropDetector.DROP && dropBeats < 7) {
            // then a white flash on each of the next beats, weaker each time
            boolean hit = bpmSure ? bpmTick : beat;
            if (hit) dropFlash = Math.max(dropFlash, 0.85 - 0.1 * dropBeats++);
        }
        if (silent) dropFlash = 0;
        int lifts = d.lifts;
        liftNow = liftSeen >= 0 && lifts != liftSeen && !silent;   // not for one found before this light started
        liftSeen = lifts;
    }

    /**
     * Adds the build-up and drop to a rendered frame of {@code n} pixels (RGB bytes): during a build-up the
     * picture moves slower and gets darker, on the drop the whole light flashes white, then flashes on the
     * beats for about a bar and a half. Call once per frame after {@link #render} or {@link #renderMatrix}.
     */
    public void applyDrop(byte[] out, int n) {
        int len = n * 3;
        if (!Tuning.dropEffects || (dropFollow > 0.99 && dropFlash < 0.01)) {
            dropHoldValid = false;
            return;
        }
        if (dropHold.length != len) { dropHold = new float[len]; dropHoldValid = false; }
        if (!dropHoldValid) {
            for (int i = 0; i < len; i++) dropHold[i] = out[i] & 255;
            dropHoldValid = true;
        }
        float follow = (float) dropFollow, dim = (float) dropDim, flash = (float) Math.min(1, dropFlash);
        for (int i = 0; i < len; i++) {
            dropHold[i] += ((out[i] & 255) - dropHold[i]) * follow;
            float v = dropHold[i] * dim;
            int px = i / 3;
            boolean dark = flashOnlyTime && (px < timeMask.length ? !timeMask[px] : px - timeMask.length >= timeMaskDots);
            out[i] = dark ? 0 : toByte(v + (255 - v) * flash);
        }
    }

    private static final double[] BAND_CENTER_HZ = {
            60, 105, 170, 255, 360, 490, 680, 950, 1260, 1640, 2140, 2700, 3350, 4080, 5650, 8100};

    private static double gainFor(double hz) {
        return hz < 430 ? Tuning.bassDb : (hz < 2400 ? Tuning.midDb : Tuning.trebleDb);
    }

    private void buildMel(double binHz, int bins) {
        melLo = new int[MEL_BINS];
        melHi = new int[MEL_BINS];
        for (int m = 0; m < MEL_BINS; m++) {
            double f0 = MEL_MIN_HZ * Math.pow(MEL_MAX_HZ / MEL_MIN_HZ, (double) m / MEL_BINS);
            double f1 = MEL_MIN_HZ * Math.pow(MEL_MAX_HZ / MEL_MIN_HZ, (double) (m + 1) / MEL_BINS);
            int lo = (int) Math.round(f0 / binHz), hi = (int) Math.round(f1 / binHz) - 1;
            lo = Math.max(1, Math.min(bins - 1, lo));
            hi = Math.max(lo, Math.min(bins - 1, hi));
            melLo[m] = lo;
            melHi[m] = hi;
        }
    }

    /** Melbank value at position x in 0..1 (linear interpolation). */
    private double melAt(double x) {
        double f = Math.max(0, Math.min(MEL_BINS - 1, x * (MEL_BINS - 1)));
        int i = (int) f;
        double t = f - i;
        return i + 1 < MEL_BINS ? mel[i] * (1 - t) + mel[i + 1] * t : mel[i];
    }

    // ================================================================== rendering

    /** Renders {@code n} pixels as RGB bytes into {@code out} (length >= 3n). */
    /** Effects used by the automatic change: the ones that follow the music best. */
    public static final int[] PARTY = {PULSE, ENERGY, POWER, SCROLL, FIRE, RAIN, ENERGY2, BLADE, EQUALIZER, BANDS, MAGNITUDE, MARCHING, BAR, SCAN, LAVA, BPM_FLASH, BPM_CHASE,
            FIREWORKS, METEOR, RIPPLE, HEARTBEAT, KALEIDO, BPM_SWEEP, BALLS, PLASMA, LIGHTNING, CONFETTI, DNA, TUNNEL};

    static boolean mirrors(int effect) {
        return Tuning.mirror && effect != PULSE && effect != STROBE && effect != SPECTRUM
                && effect != HIERARCHY && effect != EQUALIZER && effect != BLOCKS
                && effect != HEARTBEAT && effect != BREATHE && effect != KALEIDO && effect != WORDS && effect != TUNNEL;
    }

    // ---------------------------------------------------------------- LED matrix (e.g. a word clock)

    private static final int RADIAL = 48;
    private final byte[] radial = new byte[RADIAL * 3];
    private float[] colLevel = new float[0], colPeak = new float[0];

    /**
     * Renders on a grid of w columns, row by row from the top left (pixel = row * w + column).
     * Equalizer, Bands and Spectrum become vertical bars, one per column, with a falling peak dot.
     * Comets, fireworks, rain, fire, stars, ripples, water, lava, kaleidoscope, heartbeat, sweep, VU and
     * scroll have their own 2D versions (see {@link #NATIVE_2D}).
     * Every other effect is drawn as rings: the 1D effect goes from the centre of the grid outwards.
     * LEDs after the last full row (e.g. the 4 minute dots of a word clock) get the centre colour.
     */
    public void renderMatrix(int effect, int n, int w, double hue, byte[] out) {
        renderGrid(effect, n, w, hue, out);
        int h = Math.max(1, n / w);
        flashOnlyTime = false;
        if (Tuning.clockTimeOnly && w == 11 && h == 10 && effect != WORDS) timeOnly(out, n, w, h);
    }

    private void renderGrid(int effect, int n, int w, double hue, byte[] out) {
        int h = Math.max(1, n / w);
        java.util.Arrays.fill(out, 0, n * 3, (byte) 0);
        if (renderNative2D(effect, n, w, h, out)) return;
        if (effect == EQUALIZER || effect == BANDS || effect == SPECTRUM) {
            frame++;
            rollOffset = (rollOffset + Tuning.roll * 0.002) % 1.0;
            if (colLevel.length != w) { colLevel = new float[w]; colPeak = new float[w]; }
            for (int c = 0; c < w; c++) {
                int from = c * MEL_BINS / w, to = Math.max(from + 1, (c + 1) * MEL_BINS / w);
                double sum = 0;
                for (int m = from; m < to; m++) sum += mel[m];
                float v = (float) Math.min(1, 1.6 * sum / (to - from));
                if (effect == SPECTRUM) v = (float) spec[Math.min(15, c * 16 / w)];
                colLevel[c] = Math.max(v, colLevel[c] * 0.82f);
                float height = colLevel[c] * h;
                colPeak[c] = Math.max(height, colPeak[c] - 0.12f);
                int[] col = effect == SPECTRUM ? hsv(Math.min(15, c * 16 / w) * 300.0 / 16.0, 1, 1)
                        : gradient(w == 1 ? 0 : (double) c / (w - 1));
                for (int r = 0; r < h; r++) {
                    int fromBottom = h - 1 - r;
                    float lit = Math.max(0, Math.min(1, height - fromBottom));
                    int i = (r * w + c) * 3;
                    if (lit > 0) {
                        out[i] = toByte(col[0] * lit);
                        out[i + 1] = toByte(col[1] * lit);
                        out[i + 2] = toByte(col[2] * lit);
                    } else if (colPeak[c] > 0.5f && fromBottom == Math.min(h - 1, (int) colPeak[c])) {
                        out[i] = toByte(col[0] * 0.5f);
                        out[i + 1] = toByte(col[1] * 0.5f);
                        out[i + 2] = toByte(col[2] * 0.5f);
                    }
                }
            }
            int[] dot = gradient(0);
            float b = (float) bass;
            for (int i = w * h; i < n; i++) {
                out[i * 3] = toByte(dot[0] * b);
                out[i * 3 + 1] = toByte(dot[1] * b);
                out[i * 3 + 2] = toByte(dot[2] * b);
            }
            return;
        }
        render(effect, RADIAL, hue, radial);
        boolean centre = mirrors(effect);
        double cx = (w - 1) / 2.0, cy = (h - 1) / 2.0;
        double maxD = Math.hypot(cx, cy);
        for (int r = 0; r < h; r++) {
            for (int c = 0; c < w; c++) {
                double d = maxD == 0 ? 0 : Math.hypot(c - cx, r - cy) / maxD;
                int src = centre ? RADIAL / 2 + (int) Math.round(d * (RADIAL / 2 - 1)) : (int) Math.round(d * (RADIAL - 1));
                int i = (r * w + c) * 3;
                out[i] = radial[src * 3];
                out[i + 1] = radial[src * 3 + 1];
                out[i + 2] = radial[src * 3 + 2];
            }
        }
        int mid = (centre ? RADIAL / 2 : 0) * 3;
        for (int i = w * h; i < n; i++) {
            out[i * 3] = radial[mid];
            out[i * 3 + 1] = radial[mid + 1];
            out[i * 3 + 2] = radial[mid + 2];
        }
    }

    // ---------------------------------------------------------------- native 2D effects for matrices

    /** Effects that have their own 2D version on a grid instead of rings from the centre. */
    public static final int[] NATIVE_2D = {METEOR, FIREWORKS, RAIN, FIRE, TWINKLE, RIPPLE, WATER, LAVA, KALEIDO,
            HEARTBEAT, BPM_SWEEP, VU, SCROLL, WORDS, EQUALIZER, BANDS, SPECTRUM,
            AURORA, BALLS, PLASMA, LIGHTNING, CONFETTI, OCEAN, DNA, TUNNEL};

    public static boolean nativeOnMatrix(int effect) {
        for (int e : NATIVE_2D) if (e == effect) return true;
        return false;
    }

    private static final int MAX_Q = 128;
    private final double[] qX = new double[MAX_Q], qY = new double[MAX_Q], qVX = new double[MAX_Q], qVY = new double[MAX_Q],
            qLife = new double[MAX_Q], qFade = new double[MAX_Q];
    private final int[] qColor = new int[MAX_Q];
    private final boolean[] qRocket = new boolean[MAX_Q];
    private int qCount, gridW, gridH, gridEffect = -1;
    /** canvas: what stays from frame to frame (trails); pix: the frame being drawn. */
    private float[] canvas = new float[0], pix = new float[0], heat2 = new float[0], star2 = new float[0], starHue2 = new float[0];
    private double[] wave2A = new double[0], wave2B = new double[0];
    private double scrollAcc, vuPeak;
    // ripples and lava blobs on the grid
    private final double[] ring2X = new double[8], ring2Y = new double[8], ring2R = new double[8], ring2Amp = new double[8], ring2Col = new double[8];
    private int ring2Next;
    private final double[] blobX = new double[4], blobY = new double[4], blobVX = new double[4], blobVY = new double[4];
    private double blobSize;

    /** Sizes the grid buffers for a w x h picture; everything is reset when the size or the effect changes. */
    private void setupGrid(int w, int h, int effect) {
        if (w != gridW || h != gridH || effect != gridEffect) {
            gridW = w;
            gridH = h;
            gridEffect = effect;
            canvas = new float[w * h * 3];
            pix = new float[w * h * 3];
            heat2 = new float[w * h];
            star2 = new float[w * h];
            starHue2 = new float[w * h];
            wave2A = new double[w * h];
            wave2B = new double[w * h];
            qCount = 0;
            ballsReady = false;
            java.util.Arrays.fill(ring2Amp, 0);
            for (int b = 0; b < blobX.length; b++) {
                blobX[b] = rnd.nextDouble() * (w - 1);
                blobY[b] = rnd.nextDouble() * (h - 1);
                double a = rnd.nextDouble() * 2 * Math.PI;
                blobVX[b] = Math.cos(a);
                blobVY[b] = Math.sin(a);
            }
        }
    }

    private boolean renderNative2D(int effect, int n, int w, int h, byte[] out) {
        if (!nativeOnMatrix(effect) || effect == EQUALIZER || effect == BANDS || effect == SPECTRUM) return false;
        frame++;
        rollOffset = (rollOffset + Tuning.roll * 0.002) % 1.0;
        setupGrid(w, h, effect);
        java.util.Arrays.fill(pix, 0);
        switch (effect) {
            case METEOR: comets2D(); break;
            case FIREWORKS: fireworks2D(); break;
            case RAIN: rain2D(); break;
            case FIRE: fire2D(); break;
            case TWINKLE: stars2D(); break;
            case RIPPLE: ripples2D(); break;
            case WATER: water2D(); break;
            case LAVA: lava2D(); break;
            case KALEIDO: kaleido2D(); break;
            case HEARTBEAT: heart2D(); break;
            case BPM_SWEEP: sweep2D(); break;
            case VU: vu2D(); break;
            case SCROLL: spectrogram2D(); break;
            default: drawAnyGrid(effect); break;
        }
        int dots = effect == WORDS ? wordsBeat(pix, w, w * h) : -1;
        long r = 0, g = 0, b = 0;
        for (int i = 0; i < w * h; i++) {
            out[i * 3] = toByte(pix[i * 3]);
            out[i * 3 + 1] = toByte(pix[i * 3 + 1]);
            out[i * 3 + 2] = toByte(pix[i * 3 + 2]);
            r += out[i * 3] & 255;
            g += out[i * 3 + 1] & 255;
            b += out[i * 3 + 2] & 255;
        }
        // LEDs after the grid (e.g. the minute dots of a word clock): the average colour, a little boosted
        double k = 1.6 / (w * h);
        for (int i = w * h; i < n; i++) {
            out[i * 3] = toByte((float) (r * k));
            out[i * 3 + 1] = toByte((float) (g * k));
            out[i * 3 + 2] = toByte((float) (b * k));
        }
        if (dots >= 0) {   // word clock: the minute dots belong to the time, dark otherwise
            for (int i = w * h; i < n; i++) {
                float v = i - w * h < dots ? (float) (255 * dotLevel) : 0;
                out[i * 3] = toByte(v * ((dotRgb >> 16) & 255) / 255f);
                out[i * 3 + 1] = toByte(v * ((dotRgb >> 8) & 255) / 255f);
                out[i * 3 + 2] = toByte(v * (dotRgb & 255) / 255f);
            }
        }
        return true;
    }

    // ---------------------------------------------------------------- effects drawn once for strips and grids

    /**
     * The newer effects are written once, on a w x h grid: on a strip they run on a grid one row high
     * ({@link #strip2D}), on a matrix they use its real shape.
     */
    private void drawAnyGrid(int effect) {
        switch (effect) {
            case AURORA: aurora2D(); break;
            case BALLS: balls2D(); break;
            case PLASMA: plasma2D(); break;
            case LIGHTNING: lightning2D(); break;
            case CONFETTI: confetti2D(); break;
            case OCEAN: ocean2D(); break;
            case DNA: dna2D(); break;
            case TUNNEL: tunnel2D(); break;
            default: break;
        }
    }

    /** Runs a grid effect on a strip of {@code len} pixels (a grid one row high) into {@link #work}. */
    private void strip2D(int effect, int len) {
        setupGrid(len, 1, effect);
        java.util.Arrays.fill(pix, 0);
        drawAnyGrid(effect);
        System.arraycopy(pix, 0, work, 0, len * 3);
    }

    /** Grid positions in 0..span along the longer side, so shapes keep their proportions on any grid. */
    private double gridUnit() {
        return 1.0 / Math.max(1, Math.max(gridW, gridH) - 1);
    }

    private static int[] mixWhite(int[] c, double k) {
        k = Math.max(0, Math.min(1, k));
        return new int[]{(int) (c[0] + (255 - c[0]) * k), (int) (c[1] + (255 - c[1]) * k), (int) (c[2] + (255 - c[2]) * k)};
    }

    private double auroraT, auroraLvl;

    /** Northern lights: soft curtains of colour that sway and fold slowly; they hang lower and brighter on loud parts, and shimmer on the highs. */
    private void aurora2D() {
        int w = gridW, h = gridH;
        auroraT += 0.004 + 0.02 * mid;
        auroraLvl += (Math.max(vol, bass * 0.8) - auroraLvl) * 0.04;   // follows the song slowly: no flashing
        double pres = Math.min(1, presence() * 1.8);
        // a long strip gets more folds than an 11-column clock
        double span = h == 1 ? Math.max(1.5, w / 40.0) : 1.0;
        double unit = w > 1 ? span / (w - 1) : 0;
        for (int x = 0; x < w; x++) {
            double u = x * unit;
            double c1 = sin01(u * 1.3 + auroraT * 0.7), c2 = sin01(u * 2.9 - auroraT * 1.1 + 0.3), c3 = sin01(u * 0.6 + auroraT * 0.4 + 0.7);
            double curtain = Math.min(1.4, Math.pow(c1 * 0.5 + c2 * 0.3 + c3 * 0.2, 2.2) * 1.8);   // narrow bright folds
            int[] col = gradient(u * 0.35 + auroraT * 0.05 + c2 * 0.15);
            double bottom = (h - 1) * Math.min(1, 0.45 + 0.3 * c3 + 0.25 * bass);   // where the curtain ends
            for (int y = 0; y < h; y++) {
                double fall;   // brightest at the lower edge of the curtain, like a real aurora
                if (h == 1) fall = 1;
                else if (y <= bottom) fall = 0.3 + 0.7 * y / Math.max(1, bottom);
                else fall = Math.max(0, 1 - (y - bottom) / 1.5);
                double shimmer = 1 + high * 0.6 * (rnd.nextDouble() - 0.5);
                double v = pres * (0.06 + Math.min(1, curtain * fall * shimmer * (0.7 + 0.9 * auroraLvl)));
                set2(pix, x, y, col, Math.min(1, v));
            }
        }
    }

    private static final int BALLS_MAX = 5;
    private final double[] ballY = new double[BALLS_MAX], ballV = new double[BALLS_MAX], ballX = new double[BALLS_MAX], ballVX = new double[BALLS_MAX];
    private boolean ballsReady;

    /** Bouncing balls: every beat kicks the lowest ball up, as high as the bass is strong; they fall back and bounce. Up is along the strip, or up the grid. */
    private void balls2D() {
        int w = gridW, h = gridH;
        boolean strip = h == 1;
        int count = strip ? (w >= 60 ? 5 : 3) : Math.max(2, Math.min(BALLS_MAX, w / 3));
        if (!ballsReady) {
            for (int b = 0; b < BALLS_MAX; b++) {
                ballY[b] = 0;
                ballV[b] = 0;
                ballX[b] = (b + 0.5) / count * (w - 1);
                ballVX[b] = (rnd.nextDouble() - 0.5) * 0.08;
            }
            ballsReady = true;
        }
        double g = 0.003;   // heights per frame squared: a jump to the top lasts about a second
        boolean step = bpmSure ? bpmTick : beat;
        if (step && !silent) {
            int low = 0;
            for (int b = 1; b < count; b++) if (ballY[b] + ballV[b] * 8 < ballY[low] + ballV[low] * 8) low = b;
            ballV[low] = Math.max(ballV[low], Math.sqrt(2 * g * (0.35 + 0.65 * bass)));
        } else if (onset && !silent && mid > 0.5) {
            int b = rnd.nextInt(count);   // a little hop on the snares
            ballV[b] = Math.max(ballV[b], Math.sqrt(2 * g * 0.2));
        }
        for (int b = 0; b < count; b++) {
            ballV[b] -= g;
            ballY[b] += ballV[b];
            if (ballY[b] < 0) {
                ballY[b] = 0;
                ballV[b] = -ballV[b] * 0.55;
                if (ballV[b] < 0.012) ballV[b] = 0;
            }
            if (ballY[b] > 1) { ballY[b] = 1; ballV[b] = -Math.abs(ballV[b]) * 0.5; }
            if (!strip) {
                ballX[b] += ballVX[b];
                if (ballX[b] < 0 || ballX[b] > w - 1) { ballVX[b] = -ballVX[b]; ballX[b] = Math.max(0, Math.min(w - 1, ballX[b])); }
            }
        }
        fadeCanvas(strip ? 0.7 : 0.62);
        double v = Math.min(1, presence() * 3);
        for (int b = 0; b < count; b++) {
            int c = pack(gradient((double) b / count));
            if (strip) {
                dot2(canvas, ballY[b] * (w - 1), 0, c, v);
                if (w >= 60) {   // a bit wider on long strips, so a ball is more than one LED
                    dot2(canvas, ballY[b] * (w - 1) - 1, 0, c, v * 0.5);
                    dot2(canvas, ballY[b] * (w - 1) + 1, 0, c, v * 0.5);
                }
            } else {
                double by = (1 - ballY[b]) * (h - 1);
                dot2(canvas, ballX[b], by, c, v * 1.4);
                // a soft halo, so a ball reads as a ball on a small grid
                dot2(canvas, ballX[b] - 1, by, c, v * 0.25);
                dot2(canvas, ballX[b] + 1, by, c, v * 0.25);
                dot2(canvas, ballX[b], by - 1, c, v * 0.25);
                dot2(canvas, ballX[b], by + 1, c, v * 0.25);
            }
        }
        canvasToPix();
    }

    private double plasmaT;

    /** Psychedelic: the classic "plasma", liquid colours that blend and flow; faster with the mids, a jolt on every bass hit. */
    private void plasma2D() {
        int w = gridW, h = gridH;
        plasmaT += 0.01 + 0.05 * mid + (beat ? 0.08 * bass : 0);
        double pres = Math.min(1, presence() * 1.8);
        double span = h == 1 ? Math.max(2, w / 30.0) : 2.2;
        double unit = gridUnit() * span;
        double cx = (w - 1) * unit / 2 + 0.4 * Math.sin(plasmaT * 0.3), cy = (h - 1) * unit / 2 + 0.4 * Math.cos(plasmaT * 0.23);
        double t = plasmaT;
        for (int y = 0; y < h; y++) {
            for (int x = 0; x < w; x++) {
                double u = x * unit, q = y * unit;
                double p = Math.sin(u * 3.0 + t) + Math.sin(q * 2.3 - t * 1.3) + Math.sin((u + q) * 2.0 + t * 0.7)
                        + Math.sin(Math.hypot(u - cx, q - cy) * 4.0 - t * 1.7);
                double f = (p + 4) / 8;   // 0..1
                int[] c = gradient(f + t * 0.03);
                set2(pix, x, y, c, pres * (0.45 + 0.55 * Math.max(bass, vol * 0.7)) * (0.5 + 0.5 * sin01(f * 3)));
            }
        }
    }

    private int boltAge = 1000;
    private final int[] boltPath = new int[256], branchPath = new int[256];
    private int branchFrom = -1, branchTo = -1;
    private float[] boltJag = new float[0];
    private int boltStart, boltEnd, boltTint;

    /** Lightning: the hardest hits strike a jagged white bolt that flickers twice, like a real one, and light up the stormy sky. */
    private void lightning2D() {
        int w = gridW, h = gridH;
        boolean strike = beat && !silent && boltAge > 6 && (bass > 0.55 || rnd.nextDouble() < 0.3);
        if (strike) {
            boltAge = 0;
            boltTint = pack(gradient(rnd.nextDouble()));
            if (h == 1) {
                if (boltJag.length != w) boltJag = new float[w];
                int len = Math.max(2, (int) (w * (0.15 + 0.35 * bass)));
                boltStart = rnd.nextInt(Math.max(1, w - len + 1));
                boltEnd = Math.min(w, boltStart + len);
                for (int x = boltStart; x < boltEnd; x++) boltJag[x] = (float) (0.35 + 0.65 * rnd.nextDouble());
            } else {
                int x = 1 + rnd.nextInt(Math.max(1, w - 2));
                for (int y = 0; y < h && y < boltPath.length; y++) {
                    boltPath[y] = x;
                    x = Math.max(0, Math.min(w - 1, x + rnd.nextInt(3) - 1));
                }
                branchFrom = -1;
                if (h >= 5 && rnd.nextDouble() < 0.7) {   // a side branch from the upper half
                    branchFrom = h / 4 + rnd.nextInt(Math.max(1, h / 4));
                    branchTo = Math.min(h - 1, branchFrom + 2 + rnd.nextInt(Math.max(1, h / 2)));
                    int dir = rnd.nextBoolean() ? 1 : -1, bx = boltPath[branchFrom];
                    for (int y = branchFrom; y <= branchTo; y++) {
                        bx = Math.max(0, Math.min(w - 1, bx + (rnd.nextDouble() < 0.75 ? dir : 0)));
                        branchPath[y] = bx;
                    }
                }
            }
        }
        // on, off for a moment, on again a little weaker, then it fades
        double lvl = boltAge <= 2 ? 1 : boltAge == 3 ? 0.12 : boltAge <= 5 ? 0.8 : 0.8 * Math.pow(0.65, boltAge - 5);
        if (boltAge < 1000) boltAge++;
        double pres = Math.min(1, presence() * 2.5);
        double sky = 0.035 * pres + 0.1 * lvl;
        animTime += 0.004;
        for (int y = 0; y < h; y++)
            for (int x = 0; x < w; x++)
                set2(pix, x, y, gradient(0.6 + 0.15 * sin01(x * 0.05 + y * 0.1 + animTime)), sky);
        if (lvl < 0.02) return;
        int core = pack(mixWhite(new int[]{(boltTint >> 16) & 255, (boltTint >> 8) & 255, boltTint & 255}, 0.65));
        if (h == 1) {
            for (int x = boltStart; x < boltEnd && x < w; x++) {
                double edge = Math.min(1, Math.min(x - boltStart + 1, boltEnd - x) / 3.0);   // soft ends
                add2(pix, x, 0, core, lvl * boltJag[x] * edge);
            }
        } else {
            for (int y = 0; y < h && y < boltPath.length; y++) {
                add2(pix, boltPath[y], y, core, lvl);
                add2(pix, boltPath[y] - 1, y, boltTint, lvl * 0.25);
                add2(pix, boltPath[y] + 1, y, boltTint, lvl * 0.25);
            }
            if (branchFrom >= 0)
                for (int y = branchFrom; y <= branchTo && y < h; y++) add2(pix, branchPath[y], y, core, lvl * 0.6);
        }
    }

    /** Confetti: every hit scatters dots of colour all over the light, more on stronger bass; they fade out quickly. */
    private void confetti2D() {
        int cells = gridW * gridH;
        fadeCanvas(0.92);
        double rate = (beat ? 0.05 + 0.1 * bass : 0) + (onset ? 0.03 : 0) + high * high * 0.012 + 0.002 * vol;
        int births = silent ? 0 : Math.min(cells / 2 + 1, (int) Math.floor(rate * cells + rnd.nextDouble()));
        for (int k = 0; k < births; k++) {
            int at = rnd.nextInt(cells);
            int[] c = gradient(rnd.nextDouble());
            double v = 0.7 + 0.3 * rnd.nextDouble();
            canvas[at * 3] = (float) (c[0] * v);
            canvas[at * 3 + 1] = (float) (c[1] * v);
            canvas[at * 3 + 2] = (float) (c[2] * v);
        }
        canvasToPix();
    }

    private double oceanT;

    /** Ocean waves: calm waves of colour roll across, crossing each other; the crests turn to white foam on the bass. */
    private void ocean2D() {
        int w = gridW, h = gridH;
        oceanT += 0.006 + 0.012 * mid + 0.01 * bass;
        double pres = Math.min(1, presence() * 1.8);
        double unit = gridUnit() * (h == 1 ? Math.max(2, w / 25.0) : 2.0);
        double foamAt = 0.55 - 0.3 * bass;
        for (int y = 0; y < h; y++) {
            for (int x = 0; x < w; x++) {
                double u = x * unit, q = y * unit;
                double a = Math.sin(u * 2.1 + q * 0.9 - oceanT);
                double b = Math.sin(u * 3.7 - q * 1.6 + oceanT * 1.4 + 1.3);
                double c = Math.sin(u * 1.1 + q * 2.4 - oceanT * 0.6 + 2.1);
                double s = a * 0.5 + b * 0.3 + c * 0.2;   // -1..1
                double lift = s * 0.5 + 0.5;
                int[] col = gradient(0.15 + 0.35 * lift + oceanT * 0.01);
                double foam = Math.max(0, Math.min(1, (s - foamAt) / 0.45));
                set2(pix, x, y, mixWhite(col, foam * 0.7), pres * (0.3 + 0.45 * lift + 0.25 * foam));
            }
        }
    }

    private double dnaT, dnaPulse;

    /** DNA helix: two strands of different colours twist around each other, half a turn per beat; each beat makes them glow. */
    private void dna2D() {
        int w = gridW, h = gridH;
        dnaT += bpmSure ? 0.5 / Math.max(10, beatInterval) : 0.015 + 0.03 * mid;
        boolean step = bpmSure ? bpmTick : beat;
        dnaPulse = step && !silent ? 1 : dnaPulse * 0.9;
        double pres = Math.min(1, presence() * 2);
        double glow = pres * (0.65 + 0.35 * dnaPulse);
        int[] ca = gradient(0), cb = gradient(0.5);
        if (h == 1) {
            double turns = Math.max(2, w / 25.0);   // twists along the strip
            for (int x = 0; x < w; x++) {
                double ph = 2 * Math.PI * (x * turns / Math.max(1, w - 1) - dnaT);
                double s = Math.sin(ph);
                double va = Math.pow(Math.max(0, s), 0.7), vb = Math.pow(Math.max(0, -s), 0.7);
                double rung = Math.abs(s) < 0.25 ? 0.25 : 0;   // where the strands cross, a faint rung of both
                for (int ch = 0; ch < 3; ch++)
                    pix[x * 3 + ch] = (float) Math.min(255, (ca[ch] * (va + rung) + cb[ch] * (vb + rung)) * glow);
            }
            return;
        }
        double cy = (h - 1) / 2.0, amp = (h - 1) / 2.0 * 0.85;
        double turns = Math.max(1, w / 11.0);
        for (int x = 0; x < w; x++) {
            double ph = 2 * Math.PI * (x * turns / Math.max(1, w) - dnaT);
            double ya = cy + amp * Math.sin(ph), yb = cy - amp * Math.sin(ph);
            double front = Math.cos(ph);   // > 0: strand A is in front
            double da = 0.55 + 0.45 * front, db = 0.55 - 0.45 * front;
            for (int y = 0; y < h; y++) {
                double a = Math.max(0, 1 - Math.abs(y - ya) / 1.3) * da, b = Math.max(0, 1 - Math.abs(y - yb) / 1.3) * db;
                boolean between = x % 2 == 0 && y > Math.min(ya, yb) + 0.5 && y < Math.max(ya, yb) - 0.5;
                double r = between ? 0.12 : 0;
                for (int ch = 0; ch < 3; ch++)
                    pix[(y * w + x) * 3 + ch] = (float) Math.min(255, (ca[ch] * (a + r) + cb[ch] * (b + r)) * glow);
            }
        }
    }

    private double tunnelPos, tunnelPulse;

    /** Tunnel: rings rush outwards from the centre, one per beat, as if flying through a tunnel. On a grid they are squares, not circles. */
    private void tunnel2D() {
        int w = gridW, h = gridH;
        double cx = (w - 1) / 2.0, cy = (h - 1) / 2.0;
        double rings = h == 1 ? Math.max(3, w / 24.0) : 3;
        tunnelPos += bpmSure ? 1.0 / Math.max(10, beatInterval) : 0.02 + 0.04 * bass;
        boolean step = bpmSure ? bpmTick : beat;
        tunnelPulse = step && !silent ? 1 : tunnelPulse * 0.88;
        double pres = Math.min(1, presence() * 2);
        for (int y = 0; y < h; y++) {
            for (int x = 0; x < w; x++) {
                double dx = cx > 0 ? Math.abs(x - cx) / cx : 0, dy = cy > 0 ? Math.abs(y - cy) / cy : 0;
                double d = Math.max(dx, dy);
                double t = d * rings - tunnelPos;
                double band = Math.pow(sin01(t), 3);
                int[] c = gradient(Math.floor(t) / 6.0);
                set2(pix, x, y, c, pres * (0.06 + 0.94 * band) * (0.6 + 0.4 * tunnelPulse * (1 - d * 0.5)));
            }
        }
    }

    // ---------------------------------------------------------------- word clock: only the time, everything on the drop

    private final boolean[] timeMask = new boolean[110];
    private int timeMaskMinute = -1, timeMaskDots;
    private float[] clockPx = new float[0];
    /** "Effect on the whole clock": frames left with the time mask open (0 = closed). */
    private int unmaskLeft;
    /** The white drop flash ({@link #applyDrop}) stays on the time too, while only the time is shown. */
    private boolean flashOnlyTime;
    private static final int UNMASK_FRAMES = 250, UNMASK_FADE = 25;   // 5 s, half a second to open and close

    /**
     * "Only the time" on the Italian 11x10 word clock, like the clock's own "color only time" setting: the
     * effect shows only on the letters of the current time (always faintly lit while music plays, so the time
     * stays readable) and on its minute dots. On a drop or a comeback of the bass, depending on
     * {@link Tuning#clockDrop}: nothing, the whole clock lights up for a few seconds (same show as "Words on the
     * beat"), or the effect itself shows on the whole clock for 5 s; then it goes back to the time.
     */
    private void timeOnly(byte[] out, int n, int w, int h) {
        setupWords(w, w * h);
        java.time.LocalTime now = java.time.LocalTime.now();
        int minuteOfDay = now.getHour() * 60 + now.getMinute();
        if (minuteOfDay != timeMaskMinute) {
            timeMaskMinute = minuteOfDay;
            java.util.Arrays.fill(timeMask, false);
            int[] d = new int[1];
            for (int wd : italianTimeWords(now.getHour(), now.getMinute(), d))
                for (int cell : wordCells[wd]) timeMask[cell] = true;
            timeMaskDots = d[0];
        }
        int cells = w * h;
        if (clockPx.length != cells * 3) clockPx = new float[cells * 3];
        double glow = 0.12 * Math.min(1, presence() * 3);
        int[] base = gradient(0.3);
        int mode = Tuning.clockDrop;
        if (liftNow && mode == Tuning.CLOCK_DROP_SHOW) { showAge = 0; showBeatFrame = frame; }
        if (liftNow && mode == Tuning.CLOCK_DROP_EFFECT) unmaskLeft = UNMASK_FRAMES;
        if (mode != Tuning.CLOCK_DROP_SHOW) showAge = -1;
        if (mode != Tuning.CLOCK_DROP_EFFECT || silent) unmaskLeft = 0;
        // how open the mask is: 0 only the time, 1 the effect everywhere
        float open = unmaskLeft <= 0 ? 0 : Math.min(1, Math.min(UNMASK_FRAMES - unmaskLeft + 1, unmaskLeft) / (float) UNMASK_FADE);
        if (unmaskLeft > 0) unmaskLeft--;
        long r = 0, g = 0, b = 0;
        int lit = 0;
        for (int i = 0; i < cells; i++) {
            for (int ch = 0; ch < 3; ch++) {
                float raw = out[i * 3 + ch] & 255;
                float masked = timeMask[i] ? Math.max(raw, (float) (base[ch] * glow)) : 0;
                clockPx[i * 3 + ch] = masked + (raw - masked) * open;
            }
            if (timeMask[i]) {
                r += (long) clockPx[i * 3]; g += (long) clockPx[i * 3 + 1]; b += (long) clockPx[i * 3 + 2];
                lit++;
            }
        }
        // the minute dots of the time, in the average colour of the time letters
        double k = 1.4 / Math.max(1, lit);
        dotLevel = 1;
        dotRgb = (Math.min(255, (int) (r * k)) << 16) | (Math.min(255, (int) (g * k)) << 8) | Math.min(255, (int) (b * k));
        int dots = timeMaskDots;
        if (open > 0.5f) {   // effect everywhere: all the minute dots, in the effect's own colour for them
            dots = n - cells;
            dotLevel = 1;
            int c = cells * 3;
            if (n > cells) dotRgb = ((out[c] & 255) << 16) | ((out[c + 1] & 255) << 8) | (out[c + 2] & 255);
        }
        if (showAge >= 0) {
            boolean step = bpmSure ? bpmTick : beat;
            dots = dropShow(clockPx, w, h, step, bpmSure ? bpmIndex : beatCount, dots);
        }
        for (int i = 0; i < cells * 3; i++) out[i] = toByte(clockPx[i]);
        flashOnlyTime = open == 0 && showAge < 0;
        for (int i = cells; i < n; i++) {
            float v = i - cells < dots ? (float) (255 * dotLevel) : 0;
            out[i * 3] = toByte(v * ((dotRgb >> 16) & 255) / 255f);
            out[i * 3 + 1] = toByte(v * ((dotRgb >> 8) & 255) / 255f);
            out[i * 3 + 2] = toByte(v * (dotRgb & 255) / 255f);
        }
    }

    // ---------------------------------------------------------------- Words on the beat (made for word clocks)

    /** Italian 11x10 word clock face (the IlGiurgi/wordclock layout): x, y, length of each word. */
    private static final int[][] IT_WORDS = {
            {0, 0, 4}, {5, 0, 2}, {8, 0, 3},                 // 0 SONO, 1 LE, 2 ORE
            {0, 1, 1}, {2, 1, 4}, {7, 1, 3},                 // 3 È, 4 LUNA, 5 DUE
            {0, 2, 3}, {3, 2, 4}, {7, 2, 4},                 // 6 TRE, 7 OTTO, 8 NOVE
            {0, 3, 5}, {5, 3, 6},                            // 9 DIECI, 10 UNDICI
            {0, 4, 6}, {6, 4, 5},                            // 11 DODICI, 12 SETTE
            {0, 5, 7}, {8, 5, 3},                            // 13 QUATTRO, 14 SEI
            {0, 6, 6}, {7, 6, 4},                            // 15 CINQUE (hours), 16 MENO
            {0, 7, 1}, {2, 7, 2}, {5, 7, 6},                 // 17 E, 18 UN, 19 QUARTO
            {0, 8, 5}, {5, 8, 6},                            // 20 VENTI, 21 CINQUE (minutes)
            {0, 9, 5}, {6, 9, 5},                            // 22 DIECI (minutes), 23 MEZZA
    };
    /** Word index for hours 0..11 on the Italian face (1 is "È L'UNA", handled apart). */
    private static final int[] IT_HOUR = {11, 4, 5, 6, 13, 15, 14, 12, 7, 8, 9, 10};
    /** Minute words for 0, 5, ..., 55. */
    private static final int[][] IT_MIN = {
            {}, {17, 21}, {17, 22}, {17, 18, 19}, {17, 20}, {17, 20, 21}, {17, 23},
            {16, 20, 21}, {16, 20}, {16, 18, 19}, {16, 22}, {16, 21}};

    private int[][] wordCells = new int[0][];
    private float[] wordLevel = new float[0], wordHue = new float[0], letterSpark = new float[0];
    private boolean italianFace;
    private double timeFlash, dotLevel;
    private int dotRgb = 0xFFE6C8;
    private int wordsW = -1, wordsLen = -1;
    /** The drop on a word clock: frames since it started (-1 = none), last drop seen, frame of the last beat. */
    private int showAge = -1;
    private long showBeatFrame;
    private static final int SHOW_FULL = 110, SHOW_FADE = 90;   // ~2.2 s fully lit, then ~1.8 s fading back

    /** Words of the current time as the Italian clock shows it, and how many minute dots (0..4). */
    static int[] italianTimeWords(int hour, int minute, int[] dots) {
        dots[0] = minute % 5;
        int five = minute / 5;
        if (minute >= 35) hour = (hour + 1) % 24;
        int h12 = hour % 12;
        java.util.List<Integer> list = new java.util.ArrayList<>();
        if (h12 == 1) { list.add(3); list.add(4); }                 // È L'UNA
        else { list.add(0); list.add(1); list.add(IT_HOUR[h12]); }  // SONO LE ...
        if (five == 0 && h12 != 1) list.add(2);                      // ORE
        for (int wd : IT_MIN[five]) list.add(wd);
        int[] out = new int[list.size()];
        for (int i = 0; i < out.length; i++) out[i] = list.get(i);
        return out;
    }

    /** Splits the light into "words": the real ones on an Italian 11x10 clock, otherwise short runs along each row / the strip. */
    private void setupWords(int w, int len) {
        if (w == wordsW && len == wordsLen) return;
        wordsW = w;
        wordsLen = len;
        int h = Math.max(1, len / w);
        italianFace = w == 11 && h == 10;
        java.util.List<int[]> words = new java.util.ArrayList<>();
        if (italianFace) {
            for (int[] wd : IT_WORDS) {
                int[] cells = new int[wd[2]];
                for (int k = 0; k < wd[2]; k++) cells[k] = wd[1] * w + wd[0] + k;
                words.add(cells);
            }
        } else {
            Random seq = new Random(w * 31L + len);
            int runMax = h == 1 ? Math.max(2, len / 12) : 5;
            for (int r = 0; r < h; r++) {
                int x = 0;
                while (x < w) {
                    int run = Math.min(w - x, (h == 1 ? runMax / 2 : 2) + seq.nextInt(Math.max(1, runMax / 2 + 1)));
                    int[] cells = new int[run];
                    for (int k = 0; k < run; k++) cells[k] = r * w + x + k;
                    words.add(cells);
                    x += run + (h == 1 ? 0 : 1);   // a dark letter between words on a grid
                }
            }
        }
        wordCells = words.toArray(new int[0][]);
        wordLevel = new float[wordCells.length];
        wordHue = new float[wordCells.length];
        letterSpark = new float[w * h];
    }

    /**
     * Words on the beat: every beat lights two to four words in the gradient, fading over the beat; hi-hats make
     * single letters sparkle; on a word clock, every two bars the real time flashes in warm white.
     * Draws {@code w * h} pixels into {@code px}; returns how many minute dots to light (word clock only).
     */
    private int wordsBeat(float[] px, int w, int len) {
        setupWords(w, len);
        int cells = letterSpark.length;
        boolean step = bpmSure ? bpmTick : beat;
        long idx = bpmSure ? bpmIndex : beatCount;
        if (step && !silent) {
            int count = 2 + (bass > 0.6 ? 1 : 0) + (idx % 4 == 0 ? 1 : 0);
            double hue = (idx % 8) / 8.0;
            for (int k = 0; k < count; k++) {
                int wd = rnd.nextInt(wordCells.length);
                wordLevel[wd] = 1f;
                wordHue[wd] = (float) (hue + rnd.nextDouble() * 0.12);
            }
            if (italianFace && idx % 8 == 0) timeFlash = 1;
        }
        if (liftNow && Tuning.clockDrop != Tuning.CLOCK_DROP_OFF) {   // a drop or comeback: the whole clock lights up, not only some words
            showAge = 0;
            showBeatFrame = frame;
        }
        if (onset && !beat && !silent && high > 0.4) letterSpark[rnd.nextInt(cells)] = (float) (0.4 + 0.4 * high);
        float fade = (float) Math.pow(0.2, 1.0 / Math.max(10, beatInterval));   // a word is mostly faded by the next beat
        double ghost = 0.05 * presence();   // all letters faintly visible while music plays
        int[] base = gradient(0.6);
        for (int i = 0; i < cells; i++) set(px, i, (float) (base[0] * ghost), (float) (base[1] * ghost), (float) (base[2] * ghost));
        for (int wd = 0; wd < wordCells.length; wd++) {
            if (wordLevel[wd] < 0.01f) continue;
            int c = pack(gradient(wordHue[wd]));
            for (int cell : wordCells[wd]) addPx(px, cell, c, wordLevel[wd]);
            wordLevel[wd] *= fade;
        }
        int dots = 0;
        if (timeFlash > 0.02) {
            java.time.LocalTime now = java.time.LocalTime.now();
            int[] d = new int[1];
            for (int wd : italianTimeWords(now.getHour(), now.getMinute(), d))
                for (int cell : wordCells[wd]) addPx(px, cell, 0xFFE6C8, timeFlash);
            dots = d[0];
            timeFlash *= 0.94;   // stays readable for about a second
        }
        for (int i = 0; i < cells; i++) {
            if (letterSpark[i] < 0.02f) continue;
            addPx(px, i, 0xFFFFFF, letterSpark[i]);
            letterSpark[i] *= 0.8f;
        }
        dotLevel = timeFlash;
        dotRgb = 0xFFE6C8;
        if (showAge >= 0) dots = dropShow(px, w, len / Math.max(1, w), step, idx, dots);
        return dots;
    }

    /**
     * The drop on "Words on the beat": every letter lights up in a rainbow wave that flows diagonally across
     * the clock, the whole face pumps on every beat with a white ring spreading from the centre, the minute
     * dots join in; after about four seconds it fades back into the words and the real time flashes.
     */
    private int dropShow(float[] px, int w, int h, boolean step, long idx, int dots) {
        if (silent) { showAge = -1; return dots; }
        if (step) showBeatFrame = frame;
        double level = showAge < SHOW_FULL ? 1 : 1 - (showAge - SHOW_FULL) / (double) SHOW_FADE;
        level = level * level * (3 - 2 * level);   // smooth fade
        double ph = Math.min(1, (frame - showBeatFrame) / Math.max(10, beatInterval));
        double pump = 0.55 + 0.45 * Math.pow(1 - ph, 1.5);   // the whole face hits on each beat
        double ring = ph * 1.4;                               // white ring radius, centre to corners per beat
        double cx = (w - 1) / 2.0, cy = (h - 1) / 2.0, maxR = Math.hypot(cx, cy) + 1e-6;
        double shift = showAge * 0.012 + (idx % 8) / 8.0;
        for (int y = 0; y < h; y++) {
            for (int x = 0; x < w; x++) {
                int i = y * w + x;
                int[] c = gradient(frac((x + y) / (double) (w + h) * 0.9 + shift));
                double r = Math.hypot(x - cx, y - cy) / maxR;
                double white = showAge < 6 ? 1 - showAge / 6.0 : Math.max(0, 1 - Math.abs(r - ring) * 4) * 0.7 * (1 - ph);
                for (int ch = 0; ch < 3; ch++) {
                    double show = (c[ch] + (255 - c[ch]) * white) * pump;
                    px[i * 3 + ch] = (float) Math.min(255, px[i * 3 + ch] * (1 - level) + show * level);
                }
            }
        }
        if (italianFace) {   // the minute dots join in, in the colour of their corner
            dots = 4;
            dotLevel = Math.max(dotLevel, level * pump);
            dotRgb = pack(gradient(frac(shift + 0.45)));
        }
        if (++showAge >= SHOW_FULL + SHOW_FADE) {
            showAge = -1;
            if (italianFace) timeFlash = 1;   // back to the words, starting with the real time
        }
        return dots;
    }

    private static void addPx(float[] px, int i, int rgb, double v) {
        px[i * 3] = Math.min(255, px[i * 3] + (float) (((rgb >> 16) & 255) * v));
        px[i * 3 + 1] = Math.min(255, px[i * 3 + 1] + (float) (((rgb >> 8) & 255) * v));
        px[i * 3 + 2] = Math.min(255, px[i * 3 + 2] + (float) ((rgb & 255) * v));
    }

    private void spawn2(double x, double y, double vx, double vy, int rgb, double fade, boolean rocket) {
        if (qCount >= MAX_Q) return;
        qX[qCount] = x; qY[qCount] = y; qVX[qCount] = vx; qVY[qCount] = vy;
        qColor[qCount] = rgb; qLife[qCount] = 1; qFade[qCount] = fade; qRocket[qCount] = rocket;
        qCount++;
    }

    /** Removes particles that faded out or left the grid (with a margin of {@code m} pixels). */
    private void compact2(double m) {
        int alive = 0;
        for (int k = 0; k < qCount; k++) {
            if (qLife[k] > 0 && qX[k] > -m && qX[k] < gridW - 1 + m && qY[k] > -m - 2 && qY[k] < gridH - 1 + m) {
                qX[alive] = qX[k]; qY[alive] = qY[k]; qVX[alive] = qVX[k]; qVY[alive] = qVY[k];
                qColor[alive] = qColor[k]; qLife[alive] = qLife[k]; qFade[alive] = qFade[k]; qRocket[alive] = qRocket[k];
                alive++;
            }
        }
        qCount = alive;
    }

    private void add2(float[] b, int x, int y, int rgb, double v) {
        if (x < 0 || y < 0 || x >= gridW || y >= gridH || v <= 0) return;
        int i = (y * gridW + x) * 3;
        b[i] = Math.min(255, b[i] + (float) (((rgb >> 16) & 255) * v));
        b[i + 1] = Math.min(255, b[i + 1] + (float) (((rgb >> 8) & 255) * v));
        b[i + 2] = Math.min(255, b[i + 2] + (float) ((rgb & 255) * v));
    }

    private void set2(float[] b, int x, int y, int[] c, double v) {
        int i = (y * gridW + x) * 3;
        b[i] = (float) (c[0] * v);
        b[i + 1] = (float) (c[1] * v);
        b[i + 2] = (float) (c[2] * v);
    }

    /** A soft dot at (x, y), spread over the 4 nearest pixels so slow movement stays smooth. */
    private void dot2(float[] b, double x, double y, int rgb, double v) {
        int x0 = (int) Math.floor(x), y0 = (int) Math.floor(y);
        double tx = x - x0, ty = y - y0;
        add2(b, x0, y0, rgb, v * (1 - tx) * (1 - ty));
        add2(b, x0 + 1, y0, rgb, v * tx * (1 - ty));
        add2(b, x0, y0 + 1, rgb, v * (1 - tx) * ty);
        add2(b, x0 + 1, y0 + 1, rgb, v * tx * ty);
    }

    private void fadeCanvas(double f) {
        for (int i = 0; i < canvas.length; i++) canvas[i] *= (float) f;
    }

    private void canvasToPix() {
        System.arraycopy(canvas, 0, pix, 0, canvas.length);
    }

    /** Comets: every hit shoots a comet diagonally across the grid with a fading tail; louder is faster. */
    private void comets2D() {
        int w = gridW, h = gridH;
        if (onset && !silent && qCount < 8) {
            int[] c = gradient(beat ? (beatCount % 6) / 6.0 : 0.5 + rnd.nextDouble() * 0.5);
            double sp = 0.2 + 0.35 * Math.max(bass, vol);
            double a = Math.toRadians(20 + rnd.nextDouble() * 50);
            boolean fromRight = rnd.nextBoolean();
            double vx = Math.cos(a) * sp * (fromRight ? -1 : 1), vy = Math.sin(a) * sp;
            double x, y;
            if (rnd.nextBoolean()) { x = rnd.nextDouble() * (w - 1); y = -0.5; }                  // from the top edge
            else { x = fromRight ? w - 0.5 : -0.5; y = rnd.nextDouble() * h * 0.6; }              // from a side
            spawn2(x, y, vx, vy, pack(c), 0.004, false);
        }
        fadeCanvas(0.78 + 0.1 * (1 - bass));
        for (int k = 0; k < qCount; k++) {
            qX[k] += qVX[k];
            qY[k] += qVY[k];
            qLife[k] -= qFade[k];
        }
        compact2(1.5);
        for (int k = 0; k < qCount; k++) {
            dot2(canvas, qX[k], qY[k], qColor[k], 1);
            if (rnd.nextDouble() < 0.2) {
                double back = 2 + rnd.nextDouble() * 3;
                add2(canvas, (int) Math.round(qX[k] - qVX[k] * back * 3), (int) Math.round(qY[k] - qVY[k] * back * 3), 0xFFFFFF, 0.25);
            }
        }
        canvasToPix();
        for (int k = 0; k < qCount; k++) dot2(pix, qX[k], qY[k], 0xFFFFFF, 0.35);   // white-hot head
    }

    /** Fireworks: each bass hit launches a rocket from the bottom; at the top it bursts into a circle of sparks that fall. */
    private void fireworks2D() {
        int w = gridW, h = gridH;
        double g = 0.15;   // fast rocket: it bursts ~150 ms after the hit, so the burst still feels on the beat
        if (beat && !silent && qCount < MAX_Q - 24) {
            double x = 1 + rnd.nextDouble() * Math.max(0, w - 3);
            double burstRow = h * (0.1 + 0.45 * (1 - Math.max(bass, rnd.nextDouble() * 0.6)));
            double vy = -Math.sqrt(2 * g * Math.max(1, (h - 1) - burstRow));
            spawn2(x, h - 1, (rnd.nextDouble() - 0.5) * 0.04, vy, 0xFFE0B0, 0.004, true);
        }
        if (onset && !beat && !silent && high > 0.5 && rnd.nextDouble() < 0.3)
            spawn2(rnd.nextInt(w), rnd.nextInt(Math.max(1, h * 2 / 3)), 0, 0, 0xFFFFFF, 0.15, false);   // crackle on the hi-hats
        int born = qCount;
        for (int k = 0; k < born; k++) {
            if (qRocket[k]) {
                qVY[k] += g;
                if (qVY[k] >= -0.1) {
                    int sparks = 12 + rnd.nextInt(8);
                    double hue = rnd.nextDouble();
                    double power = 0.7 + 0.6 * bass;
                    for (int s = 0; s < sparks; s++) {
                        double a = rnd.nextDouble() * 2 * Math.PI, sp = (0.12 + rnd.nextDouble() * 0.25) * power;
                        spawn2(qX[k], qY[k], Math.cos(a) * sp, Math.sin(a) * sp - 0.04,
                                pack(gradient(hue + rnd.nextDouble() * 0.15)), 0.025 + rnd.nextDouble() * 0.02, false);
                    }
                    qLife[k] = 0;
                }
            } else {
                qVX[k] *= 0.94;
                qVY[k] = qVY[k] * 0.94 + 0.006;
            }
            qX[k] += qVX[k];
            qY[k] += qVY[k];
            qLife[k] -= qFade[k];
        }
        compact2(1);
        fadeCanvas(0.72);
        for (int k = 0; k < qCount; k++) dot2(canvas, qX[k], qY[k], qColor[k], qRocket[k] ? 0.9 : qLife[k] * qLife[k]);
        canvasToPix();
    }

    /** Rain: drops fall down the grid, more on the hits; bass drops, mid drops and high drops have their own colour. */
    private void rain2D() {
        int w = gridW, h = gridH;
        double rate = high * high * 0.25 + (onset ? 0.6 : 0) + (beat ? 1 + bass * 2 : 0);
        int births = silent ? 0 : (int) Math.floor(rate + rnd.nextDouble());
        for (int k = 0; k < births; k++) {
            double which = beat && k == 0 ? 0 : (high > mid ? 0.999 : 0.5);
            spawn2(rnd.nextInt(w), -0.5, 0, 0.2 + 0.2 * rnd.nextDouble() + 0.2 * vol, pack(gradient(which + rnd.nextDouble() * 0.08)), 0, false);
        }
        fadeCanvas(0.7);
        for (int k = 0; k < qCount; k++) {
            qVY[k] += 0.01;
            qY[k] += qVY[k];
            if (qY[k] >= h - 1) {   // splash on the bottom row
                int x = (int) Math.round(qX[k]);
                add2(canvas, x, h - 1, qColor[k], 1);
                add2(canvas, x - 1, h - 1, qColor[k], 0.45);
                add2(canvas, x + 1, h - 1, qColor[k], 0.45);
                qLife[k] = 0;
            }
        }
        compact2(1);
        for (int k = 0; k < qCount; k++) dot2(canvas, qX[k], qY[k], qColor[k], 1);
        canvasToPix();
    }

    /** Fire: flames rise from the bottom row and flicker; the bass feeds them and makes them taller. */
    private void fire2D() {
        int w = gridW, h = gridH;
        double cool = 0.14 + 0.2 * (1 - bass);    // calm parts: short flames, heavy bass: they reach the top
        for (int y = 0; y < h - 1; y++) {   // top first, so the rows below are still last frame's
            for (int x = 0; x < w; x++) {
                int below = (y + 1) * w;
                float sum = heat2[below + x] * 2 + heat2[below + Math.max(0, x - 1)] + heat2[below + Math.min(w - 1, x + 1)]
                        + (y + 2 < h ? heat2[(y + 2) * w + x] : heat2[below + x]);
                heat2[y * w + x] = Math.max(0, sum / 5f * 0.95f - (float) (rnd.nextDouble() * cool));
            }
        }
        double p = presence();
        for (int x = 0; x < w; x++)
            heat2[(h - 1) * w + x] = silent ? heat2[(h - 1) * w + x] * 0.8f
                    : (float) Math.min(1.5, p * (0.45 + 0.55 * rnd.nextDouble()) + bass * 0.7 * rnd.nextDouble() + (beat ? 0.4 : 0));
        for (int y = 0; y < h; y++) {
            for (int x = 0; x < w; x++) {
                float hv = heat2[y * w + x];
                double sat = Math.max(0, Math.min(1, 1 - (hv - 1) * 2));
                set2(pix, x, y, hsv(Math.min(1, hv * hv) * 36, sat, Math.min(1, hv * 1.8)), 1);
            }
        }
    }

    /** Starry sky: a dim night in the gradient with stars all over the grid that light up on the highs. */
    private void stars2D() {
        int w = gridW, h = gridH, cells = w * h;
        int births = silent ? 0 : (int) Math.floor((0.002 + high * high * 0.02 + (onset ? 0.025 : 0)) * cells + rnd.nextDouble());
        for (int k = 0; k < births; k++) {
            int at = rnd.nextInt(cells);
            if (star2[at] < 0.3f) { star2[at] = (float) (0.8 + 0.2 * rnd.nextDouble()); starHue2[at] = (float) rnd.nextDouble(); }
        }
        double night = 0.12 * presence();
        for (int y = 0; y < h; y++) {
            for (int x = 0; x < w; x++) {
                int i = y * w + x;
                int[] bg = gradient((x + y) / (double) Math.max(1, w + h - 2) * 0.5 + animTime * 0.02);
                double tw = star2[i] * (0.75 + 0.25 * Math.sin(frame * 0.4 + i));
                int[] sc = gradient(starHue2[i]);
                pix[i * 3] = (float) (bg[0] * night + (255 * 0.6 + sc[0] * 0.4) * tw);
                pix[i * 3 + 1] = (float) (bg[1] * night + (255 * 0.6 + sc[1] * 0.4) * tw);
                pix[i * 3 + 2] = (float) (bg[2] * night + (255 * 0.6 + sc[2] * 0.4) * tw);
                star2[i] *= 0.95f;
            }
        }
        animTime += 0.02;
    }

    /** Ripples: every beat drops a ring that spreads over the grid; the first beat of the bar from the centre, the others anywhere. */
    private void ripples2D() {
        int w = gridW, h = gridH;
        boolean step = bpmSure ? bpmTick : beat;
        if (step && !silent) {
            long idx = bpmSure ? bpmIndex : beatCount;
            boolean centre = idx % 4 == 0;
            ring2X[ring2Next] = centre ? (w - 1) / 2.0 : rnd.nextDouble() * (w - 1);
            ring2Y[ring2Next] = centre ? (h - 1) / 2.0 : rnd.nextDouble() * (h - 1);
            ring2R[ring2Next] = 0;
            ring2Amp[ring2Next] = 0.7 + 0.3 * bass;
            ring2Col[ring2Next] = (idx % 6) / 6.0;
            ring2Next = (ring2Next + 1) % ring2X.length;
        }
        double reach = Math.hypot(w, h);
        double speed = bpmSure && beatInterval > 0 ? reach * 0.6 / Math.max(15, beatInterval * 1.6) : 0.2;
        double width = 0.9 + 0.8 * mid;
        double base = 0.08 * presence();
        int[] bg = gradient(0.75);
        for (int i = 0; i < w * h; i++) set(pix, i, (float) (bg[0] * base), (float) (bg[1] * base), (float) (bg[2] * base));
        for (int r = 0; r < ring2X.length; r++) {
            if (ring2Amp[r] <= 0.01) continue;
            int c = pack(gradient(ring2Col[r]));
            for (int y = 0; y < h; y++) {
                for (int x = 0; x < w; x++) {
                    double d = Math.abs(Math.hypot(x - ring2X[r], y - ring2Y[r]) - ring2R[r]) / width;
                    if (d < 1) add2(pix, x, y, c, ring2Amp[r] * (1 - d * d));
                }
            }
            ring2R[r] += speed;
            ring2Amp[r] *= 0.97;
            if (ring2R[r] > reach + width) ring2Amp[r] = 0;
        }
    }

    /** Water: drops fall on the surface on the hits and the waves spread, bounce off the edges and cross each other. */
    private void water2D() {
        int w = gridW, h = gridH;
        if (!silent && (beat || (onset && rnd.nextDouble() < 0.5))) {
            int at = rnd.nextInt(w * h);
            wave2A[at] += 1.2 + 1.5 * bass;
        }
        if (!silent && rnd.nextDouble() < high * 0.15) wave2A[rnd.nextInt(w * h)] += 0.5;   // light drizzle on the highs
        for (int y = 0; y < h; y++) {
            for (int x = 0; x < w; x++) {
                int i = y * w + x;
                // 4 sides + 4 corners (corners help against the chequerboard you get on small grids)
                double side = at(wave2A, x - 1, y) + at(wave2A, x + 1, y) + at(wave2A, x, y - 1) + at(wave2A, x, y + 1);
                double corner = at(wave2A, x - 1, y - 1) + at(wave2A, x + 1, y - 1) + at(wave2A, x - 1, y + 1) + at(wave2A, x + 1, y + 1);
                wave2B[i] = (side * 0.35 + corner * 0.15 - wave2B[i]) * 0.94;
            }
        }
        double[] t = wave2A; wave2A = wave2B; wave2B = t;
        double base = 0.18 * presence();
        animTime += 0.01;
        for (int y = 0; y < h; y++) {
            for (int x = 0; x < w; x++) {
                double v = wave2A[y * w + x];
                double lift = Math.min(1, Math.abs(v) * 1.6);
                int[] c = gradient(0.5 + (x + y) / (double) Math.max(1, w + h - 2) * 0.3 + v * 0.15 + animTime * 0.02);
                set2(pix, x, y, c, Math.min(1, base + lift * 0.9));
            }
        }
    }

    private double at(double[] g, int x, int y) {
        return x < 0 || y < 0 || x >= gridW || y >= gridH ? 0 : g[y * gridW + x];
    }

    /** Lava lamp: four soft blobs float around and melt into each other; they grow with the bass and move faster with the mids. */
    private void lava2D() {
        int w = gridW, h = gridH;
        blobSize += ((1.4 + 1.6 * bass) - blobSize) * 0.1;
        double speed = 0.02 + 0.08 * mid;
        for (int b = 0; b < blobX.length; b++) {
            blobX[b] += blobVX[b] * speed;
            blobY[b] += blobVY[b] * speed;
            if (blobX[b] < 0 || blobX[b] > w - 1) { blobVX[b] = -blobVX[b]; blobX[b] = Math.max(0, Math.min(w - 1, blobX[b])); }
            if (blobY[b] < 0 || blobY[b] > h - 1) { blobVY[b] = -blobVY[b]; blobY[b] = Math.max(0, Math.min(h - 1, blobY[b])); }
        }
        animTime += 0.003;
        double pres = Math.min(1, presence() * 1.8);
        double r2 = blobSize * blobSize;
        for (int y = 0; y < h; y++) {
            for (int x = 0; x < w; x++) {
                double field = 0, hue = 0;
                for (int b = 0; b < blobX.length; b++) {
                    double dx = x - blobX[b], dy = y - blobY[b];
                    double f = r2 / (dx * dx + dy * dy + 0.6);
                    field += f;
                    hue += f * b / (double) blobX.length;
                }
                double v = Math.max(0, Math.min(1, (field - 0.5) / 0.8));
                v = v * v * (3 - 2 * v);
                int[] c = gradient(hue / Math.max(1e-6, field) + animTime);
                set2(pix, x, y, c, pres * (0.05 + 0.95 * v));
            }
        }
    }

    /** Kaleidoscope: a pattern mirrored 8 ways around the centre that spins with the mids and turns around on strong beats. */
    private void kaleido2D() {
        int w = gridW, h = gridH;
        if (beat && bass > 0.7 && rnd.nextDouble() < 0.35) kaleidoDir = -kaleidoDir;
        kaleidoSpeed += ((0.002 + 0.02 * mid) * kaleidoDir - kaleidoSpeed) * 0.15;
        kaleidoPos += kaleidoSpeed;
        double pres = Math.min(1, presence() * 1.8);
        double cx = (w - 1) / 2.0, cy = (h - 1) / 2.0;
        double slice = Math.PI / 4;
        for (int y = 0; y < h; y++) {
            for (int x = 0; x < w; x++) {
                double dx = x - cx, dy = y - cy, rad = Math.hypot(dx, dy);
                // angle folded into one of 8 mirrored slices, turning with kaleidoPos
                double ang = ((Math.atan2(dy, dx) + kaleidoPos * 2 * Math.PI) % slice + slice) % slice;
                double fold = Math.min(ang, slice - ang) / slice * 2;   // 0 on the slice edges, 1 in the middle
                double t = sin01(rad * 0.2 - kaleidoPos * 3 + fold * 0.3);
                double v = pres * (0.35 + 0.65 * Math.max(bass * 0.7, t));
                int[] c = gradient(t * 0.4 + fold * 0.12 + kaleidoPos);
                set2(pix, x, y, c, v);
            }
        }
    }

    /** Heartbeat: a heart in the middle of the grid that beats twice on every beat, like a real one. */
    private void heart2D() {
        int w = gridW, h = gridH;
        boolean step = bpmSure ? bpmTick : beat;
        if (step && !silent) { heartA = 1; heartDelay = 9; }
        if (heartDelay > 0 && --heartDelay == 0) heartB = 0.65;
        heartA *= 0.9;
        heartB *= 0.9;
        double pres = Math.min(1, presence() * 3);
        double v = Math.max(heartA, heartB) * pres;
        double size = Math.min(w / 2.4, h / 2.3) * (0.78 + 0.25 * v);
        double cx = (w - 1) / 2.0, cy = (h - 1) / 2.0 + size * 0.1;
        int[] c = gradient(0), glow = gradient(0.3);
        for (int y = 0; y < h; y++) {
            for (int x = 0; x < w; x++) {
                int inside = 0;   // 3x3 samples per pixel for smooth edges
                for (int sy = 0; sy < 3; sy++) {
                    for (int sx = 0; sx < 3; sx++) {
                        double X = (x - 1 / 3.0 + sx / 3.0 - cx) / size, Y = -(y - 1 / 3.0 + sy / 3.0 - cy) / size;
                        double q = X * X + Y * Y - 1;
                        if (q * q * q - X * X * Y * Y * Y <= 0) inside++;
                    }
                }
                double cover = inside / 9.0;
                double lvl = cover * (0.18 * pres + 0.82 * v);
                double edge = 1 - cover;
                set2(pix, x, y, new int[]{(int) (c[0] * (1 - edge * 0.5) + glow[0] * edge * 0.5),
                        (int) (c[1] * (1 - edge * 0.5) + glow[1] * edge * 0.5), (int) (c[2] * (1 - edge * 0.5) + glow[2] * edge * 0.5)}, lvl);
            }
        }
    }

    /** Sweep: a bright band crosses the grid once per beat, back and forth; every bar it switches between across and down. */
    private void sweep2D() {
        int w = gridW, h = gridH;
        double ph = bpmSure ? bpmPhase : Math.min(1, (frame - lastBeatFrame) / Math.max(10, beatInterval));
        long idx = bpmSure ? bpmIndex : beatCount;
        double eased = 0.5 - 0.5 * Math.cos(Math.PI * ph);
        double at = idx % 2 == 0 ? eased : 1 - eased;
        boolean down = (idx / 4) % 2 == 1;
        int len = down ? h : w;
        double width = Math.max(1.5 / len, 0.22);
        int[] c = gradient(((idx / 2) % 6) / 6.0);
        double pres = Math.min(1, presence() * 3);
        for (int y = 0; y < h; y++) {
            for (int x = 0; x < w; x++) {
                double d = Math.abs(pos(down ? y : x, len) - at) / width;
                double v = d < 1 ? (1 - d) * (1 - d) : 0;
                set2(pix, x, y, c, (v + 0.08) * pres);
            }
        }
    }

    /** VU meter: the grid fills up from the bottom with the volume, green to red, with a peak line that falls back. */
    private void vu2D() {
        int w = gridW, h = gridH;
        double level = vol * h;
        vuPeak = Math.max(level, vuPeak - 0.08);
        for (int y = 0; y < h; y++) {
            int fromBottom = h - 1 - y;
            double d = h == 1 ? 0 : (double) fromBottom / (h - 1);
            int[] c = {(int) Math.min(255, 510 * d), (int) Math.min(255, 510 * (1 - d)), 0};
            double lit = Math.max(0, Math.min(1, level - fromBottom));
            boolean peak = vuPeak > 0.5 && fromBottom == Math.min(h - 1, (int) vuPeak);
            for (int x = 0; x < w; x++) set2(pix, x, y, c, lit > 0 ? lit : (peak ? 0.6 : 0));
        }
    }

    /** Scroll: a moving picture of the music. Each column is a moment (bass at the bottom, highs at the top) and it flows to the left. */
    private void spectrogram2D() {
        int w = gridW, h = gridH;
        scrollAcc += 0.04 + 0.03 * Tuning.scrollSpeed;
        while (scrollAcc >= 1) {
            scrollAcc -= 1;
            for (int y = 0; y < h; y++) {
                int row = y * w * 3;
                System.arraycopy(canvas, row + 3, canvas, row, (w - 1) * 3);
                canvas[row + (w - 1) * 3] = canvas[row + (w - 1) * 3 + 1] = canvas[row + (w - 1) * 3 + 2] = 0;
            }
        }
        fadeCanvas(0.99);
        for (int y = 0; y < h; y++) {
            double f = h == 1 ? 0 : (double) (h - 1 - y) / (h - 1);   // 0 = bottom row = bass
            double v = Math.min(1, melAt(f) * 1.3);
            int[] c = gradient(f * 0.9);
            int i = (y * w + w - 1) * 3;
            canvas[i] = Math.max(canvas[i], (float) (c[0] * v));
            canvas[i + 1] = Math.max(canvas[i + 1], (float) (c[1] * v));
            canvas[i + 2] = Math.max(canvas[i + 2], (float) (c[2] * v));
        }
        canvasToPix();
    }

    public void render(int effect, int n, double hue, byte[] out) {
        boolean mirror = mirrors(effect);
        frame++;
        int len = mirror ? (n + 1) / 2 : n;
        if (work.length != len * 3) work = new float[len * 3];
        java.util.Arrays.fill(work, 0);
        rollOffset = (rollOffset + Tuning.roll * 0.002) % 1.0;

        switch (effect) {
            case ENERGY: energy(len); break;
            case SCROLL: scroll(len); break;
            case WAVELENGTH: wavelength(len); break;
            case BANDS: bands(len); break;
            case POWER: power(len); break;
            case RAIN: rain(len); break;
            case MAGNITUDE: magnitude(len); break;
            case STROBE: strobe(len); break;
            case MELT: melt(len); break;
            case PITCH: pitch(len); break;
            case VU: vu(len); break;
            case SPECTRUM: spectrum(len); break;
            case EQUALIZER: equalizer(len); break;
            case BLOCKS: blocks(len); break;
            case BLADE: blade(len); break;
            case ENERGY2: energy2(len); break;
            case FIRE: fire(len); break;
            case LAVA: lava(len); break;
            case MARCHING: marching(len); break;
            case WATER: water(len); break;
            case REAL_STROBE: realStrobe(len); break;
            case BAR: bar(len); break;
            case SCAN: scan(len); break;
            case HIERARCHY: hierarchy(len); break;
            case CRAWLER: crawler(len); break;
            case BPM_FLASH: bpmFlash(len); break;
            case BPM_CHASE: bpmChase(len); break;
            case FIREWORKS: fireworks(len); break;
            case METEOR: meteor(len); break;
            case RIPPLE: ripple(len); break;
            case TWINKLE: twinkle(len); break;
            case BREATHE: breathe(len); break;
            case HEARTBEAT: heartbeat(len); break;
            case KALEIDO: kaleido(len); break;
            case BPM_SWEEP: bpmSweep(len); break;
            case WORDS: wordsBeat(work, len, len); break;
            case AURORA: case BALLS: case PLASMA: case LIGHTNING: case CONFETTI: case OCEAN: case DNA: case TUNNEL:
                strip2D(effect, len); break;
            default: pulse(len, hue); break;
        }

        if (Tuning.blur > 0 && effect != PULSE && effect != STROBE && effect != HIERARCHY && effect != REAL_STROBE
                && effect != HEARTBEAT && effect != BREATHE && effect != WORDS && effect != LIGHTNING && effect != CONFETTI)
            blur(work, len, Tuning.blur);

        for (int i = 0; i < n; i++) {
            // mirrored: index 0 of the effect is the centre of the strip
            int src = mirror ? Math.abs(i - n / 2) - ((n % 2 == 0 && i < n / 2) ? 1 : 0) : i;
            src = Math.max(0, Math.min(len - 1, src));
            out[i * 3] = toByte(work[src * 3]);
            out[i * 3 + 1] = toByte(work[src * 3 + 1]);
            out[i * 3 + 2] = toByte(work[src * 3 + 2]);
        }
    }

    // ---------------------------------------------------------------- effects

    private void pulse(int len, double hue) {
        int[] c = hsv(hue + colorShift * 360, 1, bass);
        for (int i = 0; i < len; i++) set(work, i, c[0], c[1], c[2]);
    }

    /** LedFx Energy: bars from the origin whose lengths follow lows (red), mids (green), highs (blue). */
    private void energy(int len) {
        int lo = (int) Math.round(len * bass), mi = (int) Math.round(len * mid), hi = (int) Math.round(len * high);
        int[] cl = gradient(0), cm = gradient(0.5), ch = gradient(0.999);
        for (int i = 0; i < len; i++) {
            float r = 0, g = 0, b = 0;
            if (Tuning.additive) {
                if (i < lo) { r += cl[0]; g += cl[1]; b += cl[2]; }
                if (i < mi) { r += cm[0]; g += cm[1]; b += cm[2]; }
                if (i < hi) { r += ch[0]; g += ch[1]; b += ch[2]; }
            } else {
                // overlap: the shortest bar is drawn on top
                if (i < lo) { r = cl[0]; g = cl[1]; b = cl[2]; }
                if (i < mi) { r = cm[0]; g = cm[1]; b = cm[2]; }
                if (i < hi) { r = ch[0]; g = ch[1]; b = ch[2]; }
            }
            set(work, i, r, g, b);
        }
        pixelFilter(len, 0.6f, 0.35f);
    }

    /** LedFx Scroll: colours for lows/mids/highs are injected at the origin and scroll outward, fading. */
    private void scroll(int len) {
        if (scroll.length != len * 3) scroll = new float[len * 3];
        int speed = Math.max(1, Math.round(Tuning.scrollSpeed * len / 150f));
        System.arraycopy(scroll, 0, scroll, speed * 3, Math.max(0, (len - speed) * 3));
        for (int i = 0; i < scroll.length; i++) scroll[i] *= 0.97f;
        int[] cl = gradient(0), cm = gradient(0.5), ch = gradient(0.999);
        float r = (float) (cl[0] * bass + cm[0] * mid + ch[0] * high);
        float g = (float) (cl[1] * bass + cm[1] * mid + ch[1] * high);
        float b = (float) (cl[2] * bass + cm[2] * mid + ch[2] * high);
        for (int i = 0; i < speed && i < len; i++) set(scroll, i, r, g, b);
        System.arraycopy(scroll, 0, work, 0, len * 3);
    }

    /** LedFx Wavelength: the melbank stretched over the strip, coloured by the gradient. */
    private void wavelength(int len) {
        for (int i = 0; i < len; i++) {
            double x = len == 1 ? 0 : (double) i / (len - 1);
            int[] c = gradient(x);
            double v = melAt(x);
            set(work, i, (float) (c[0] * v), (float) (c[1] * v), (float) (c[2] * v));
        }
    }

    /** LedFx Bands: 6 blocks, each a bar as long as the loudest part of its frequency range. */
    private void bands(int len) {
        int count = Math.min(6, len);
        for (int bnd = 0; bnd < count; bnd++) {
            int start = bnd * len / count, end = (bnd + 1) * len / count;
            double peak = 0;
            for (int m = bnd * MEL_BINS / count; m < (bnd + 1) * MEL_BINS / count; m++) peak = Math.max(peak, mel[m]);
            int lit = (int) Math.round(peak * (end - start));
            int[] c = gradient((double) bnd / count);
            for (int i = start; i < start + lit && i < end; i++) set(work, i, c[0], c[1], c[2]);
        }
    }

    /** LedFx Power: gradient background from the melbank, a bass bar, white sparks on hits. */
    private void power(int len) {
        if (sparks.length != len * 3) { sparks = new float[len * 3]; bassBar = new float[len * 3]; }
        for (int i = 0; i < sparks.length; i++) { sparks[i] *= 0.85f; bassBar[i] *= 0.95f; }
        if (onset) {
            for (int k = 0; k < Math.max(1, len / 20); k++) set(sparks, rnd.nextInt(len), 255, 255, 255);
        }
        bassSlow = bass > bassSlow ? bassSlow + (bass - bassSlow) * 0.8 : bassSlow + (bass - bassSlow) * 0.1;
        int idx = (int) (bassSlow * len);
        int[] bc = gradient(bassSlow);
        for (int i = 0; i < idx; i++) set(bassBar, i, bc[0], bc[1], bc[2]);
        for (int i = 0; i < len; i++) {
            double x = len == 1 ? 0 : (double) i / (len - 1);
            int[] c = gradient(x);
            double v = melAt(x);
            for (int ch = 0; ch < 3; ch++) work[i * 3 + ch] = (float) (c[ch] * v) + bassBar[i * 3 + ch] + sparks[i * 3 + ch];
        }
    }

    /** LedFx Rain: a sudden rise in lows/mids/highs drops a red/green/blue ripple at a random spot. */
    private void rain(int len) {
        if (dropAge.length != len) { dropAge = new int[len]; dropColor = new float[len * 3]; }
        double[] in = {bass, mid, high};
        double[] sens = {0.25, 0.15, 0.15};
        int[][] col = {gradient(0), gradient(0.5), gradient(0.999)};
        for (int k = 0; k < 3; k++) {
            if (in[k] - rainFilt[k] > sens[k]) {
                int at = rnd.nextInt(len);
                dropAge[at] = 1;
                set(dropColor, at, col[k][0], col[k][1], col[k][2]);
            }
            double alpha = in[k] > rainFilt[k] ? 0.99 : 0.5;
            rainFilt[k] += (in[k] - rainFilt[k]) * alpha;
        }
        final int frames = 24;
        for (int at = 0; at < len; at++) {
            int age = dropAge[at];
            if (age == 0) continue;
            double radius = age * Math.max(0.8, len / 120.0), fade = 1.0 - (double) age / frames;
            int reach = (int) Math.ceil(radius + 3);
            for (int d = -reach; d <= reach; d++) {
                int i = at + d;
                if (i < 0 || i >= len) continue;
                double v = Math.max(0, 1 - Math.abs(Math.abs(d) - radius) / 2.5) * fade;
                for (int ch = 0; ch < 3; ch++) work[i * 3 + ch] += (float) (dropColor[at * 3 + ch] * v);
            }
            dropAge[at] = age + 1 >= frames ? 0 : age + 1;
        }
    }

    /** LedFx Magnitude: the whole gradient, brightness following the bass. */
    private void magnitude(int len) {
        for (int i = 0; i < len; i++) {
            int[] c = gradient(len == 1 ? 0 : (double) i / (len - 1));
            set(work, i, (float) (c[0] * bass), (float) (c[1] * bass), (float) (c[2] * bass));
        }
    }

    /** Flash on every detected beat, colour stepping through the gradient. */
    private void strobe(int len) {
        if (beat) strobe = 1;
        else strobe *= 0.7;
        if (silent) strobe = 0;
        int[] c = gradient((beatCount % 8) / 8.0);
        double v = strobe * strobe;
        for (int i = 0; i < len; i++) set(work, i, (float) (c[0] * v), (float) (c[1] * v), (float) (c[2] * v));
    }

    /** LedFx Melt: slow liquid colour waves that speed up with the bass. */
    private void melt(int len) {
        meltTime += 0.02 + bass * 0.08;
        double t1 = frac(meltTime / 5.0), t2 = frac(meltTime / 6.5);
        for (int i = 0; i < len; i++) {
            double x = 1.0 - (len == 1 ? 0 : (double) i / (len - 1));
            double v = sin01(x);
            v = sin01(v + t1);
            v = sin01(v + t1);
            v = v * v;
            v *= Math.sqrt(Math.max(vol, bass)); // dark when the music stops
            int[] c = hsv((x + t2) * 360.0, 1, v);
            set(work, i, c[0], c[1], c[2]);
        }
    }

    /** LedFx Pitch Spectrum: the melbank lights the strip in the colour of the dominant note. */
    private void pitch(int len) {
        if (pitch.length != len * 3) pitch = new float[len * 3];
        int[] note = {0, 0, 0};
        if (majorPeakHz > 60) {
            double x = Math.max(0, Math.min(1, log2(majorPeakHz / 80.0) / log2(2000.0 / 80.0)));
            note = gradient(x);
        }
        for (int i = 0; i < len; i++) {
            double m = melAt(len == 1 ? 0 : (double) i / (len - 1));
            for (int ch = 0; ch < 3; ch++) {
                float v = (float) (pitch[i * 3 + ch] * (1 - m) + note[ch] * m);
                pitch[i * 3 + ch] = v * 0.9f;
            }
        }
        System.arraycopy(pitch, 0, work, 0, len * 3);
    }

    private void vu(int len) {
        int lit = (int) Math.round(vol * len);
        for (int i = 0; i < lit && i < len; i++) {
            double d = len == 1 ? 0 : (double) i / (len - 1);
            set(work, i, (float) Math.min(255, 510 * d), (float) Math.min(255, 510 * (1 - d)), 0);
        }
    }

    private void spectrum(int len) {
        for (int i = 0; i < len; i++) {
            int b = Math.min(15, i * 16 / Math.max(1, len));
            int[] c = hsv(b * 300.0 / 16.0, 1, spec[b]);
            set(work, i, c[0], c[1], c[2]);
        }
    }

    // ---------------------------------------------------------------- more LedFx effects

    /** Music "presence": 0 in silence, used to make the atmospheric effects go dark. */
    private double presence() {
        return Math.sqrt(Math.max(vol, bass));
    }

    private double pos(int i, int len) {
        return len == 1 ? 0 : (double) i / (len - 1);
    }

    /** LedFx Equalizer: the strip split in segments, each lit as far as its frequency range is loud. */
    private void equalizer(int len) {
        int segs = Math.min(8, len);
        for (int sgm = 0; sgm < segs; sgm++) {
            int start = sgm * len / segs, end = (sgm + 1) * len / segs;
            double sum = 0;
            int cnt = 0;
            for (int m = sgm * MEL_BINS / segs; m < (sgm + 1) * MEL_BINS / segs; m++) { sum += mel[m]; cnt++; }
            double v = cnt > 0 ? Math.min(1, 1.6 * sum / cnt) : 0;
            int lit = (int) Math.round(v * (end - start));
            for (int i = start; i < start + lit && i < end; i++) {
                int[] c = gradient(pos(i, len));
                set(work, i, c[0], c[1], c[2]);
            }
        }
    }

    /** LedFx Blocks: blocks of the gradient whose brightness follows their frequency range. */
    private void blocks(int len) {
        int count = Math.min(6, len);
        for (int bl = 0; bl < count; bl++) {
            int start = bl * len / count, end = (bl + 1) * len / count;
            double peak = 0;
            for (int m = bl * MEL_BINS / count; m < (bl + 1) * MEL_BINS / count; m++) peak = Math.max(peak, mel[m]);
            int[] c = gradient((double) bl / count);
            for (int i = start; i < end; i++) set(work, i, (float) (c[0] * peak), (float) (c[1] * peak), (float) (c[2] * peak));
        }
    }

    /** LedFx Blade Power+: a rainbow bar as long as the bass, leaving a fading trail. */
    private void blade(int len) {
        if (blade.length != len) blade = new float[len];
        bladeLen = Math.min(1, bass * 1.2);
        int idx = (int) (bladeLen * len);
        for (int i = 0; i < len; i++) {
            blade[i] *= 0.82f;
            if (i < idx) blade[i] = 1;
            int[] c = hsv(pos(i, len) * 360, 1, blade[i]);
            set(work, i, c[0], c[1], c[2]);
        }
    }

    /** LedFx Energy 2: soft moving waves whose colour and position shift with the bass. */
    private void energy2(int len) {
        animTime += 0.01;
        double t1 = frac(animTime);
        double p = presence();
        for (int i = 0; i < len; i++) {
            double v = frac(pos(i, len) + 2.0 * sin01(t1 + 0.6 * bass));
            v = 1 - Math.abs(2 * v - 1); // triangle
            v = v * v;
            boolean white = v >= 0.9 - 0.9 * bass;
            int[] c = hsv((bass * 0.5 + t1) * 360, white ? 0 : 1, v * p);
            set(work, i, c[0], c[1], c[2]);
        }
    }

    /** LedFx Fire: sparks rise from the base and cool down; the bass feeds the flames. */
    private void fire(int len) {
        if (heat.length != len) heat = new float[len];
        float cooling = (float) (0.90 + bass * 0.08);
        for (int i = 0; i < len; i++) heat[i] *= cooling;
        for (int i = len - 1; i >= 3; i--) heat[i] = (heat[i - 1] + heat[i - 2] * 2 + heat[i - 3]) / 4f;
        int sparks = 2 + (int) (bass * 6);
        for (int k = 0; k < sparks; k++) {
            int at = rnd.nextInt(Math.max(1, Math.min(len, 5 + len / 10)));
            heat[at] = Math.min(1.5f, heat[at] + (float) (0.4 + bass * 1.5 * rnd.nextDouble()));
        }
        double p = presence();
        for (int i = 0; i < len; i++) {
            float hv = heat[i];
            double h = Math.min(1, hv * hv) * 0.1;
            double sat = Math.max(0, Math.min(1, 1 - (hv - 1) * 2));
            double v = Math.min(1, hv * 2) * p;
            int[] c = hsv(h * 360, sat, v);
            set(work, i, c[0], c[1], c[2]);
        }
    }

    /** LedFx Lava lamp: slow blobs of colour, a little faster and brighter with the bass. */
    private void lava(int len) {
        animTime += 0.004 * (1 + bass);
        double t1 = frac(animTime), t2 = frac(animTime * 2);
        double p = presence();
        for (int i = 0; i < len; i++) {
            double x = pos(i, len);
            double w1 = sin01(t1 + x), w2 = sin01(t2 - x);
            double w3 = sin01(frac(x + w1 + w2));
            double h = t1 + x + (w1 + 0.1) * (w2 + bass * 0.7) * (w3 + bass * 0.9) * 0.1;
            double v = (w1 + 0.1) * (w2 + bass * 0.7) * (w3 + bass * 0.9) + 0.3;
            v = Math.min(1, v * v);
            int[] c = hsv(h * 360, 1, v * p);
            set(work, i, c[0], c[1], c[2]);
        }
    }

    /** LedFx Marching: bands of colour that march along, pushed by the bass. */
    private void marching(int len) {
        animTime += 0.003 + bass * 0.02;
        double t1 = frac(animTime * 20), t2 = animTime;
        double p = presence();
        for (int i = 0; i < len; i++) {
            double x = pos(i, len);
            double w1 = sin01(t1 + x);
            double h = sin01(sin01(w1 - x));
            double w2 = sin01(t2 + 2 - x * 10);
            double v = Math.max(0, w1 - w2);
            int[] c = hsv(h * 360, 1, Math.min(1, v) * p);
            set(work, i, c[0], c[1], c[2]);
        }
    }

    /** LedFx Water: a 1D ripple simulation; bass, mids and highs drop "stones" in the water. */
    private void water(int len) {
        if (waterA.length != len) { waterA = new double[len]; waterB = new double[len]; }
        if (len < 5) return;
        drop(1, bass * 1.5);
        drop(len / 2, bass * 1.5);
        drop(len - 2, bass * 1.5);
        drop((int) (len * frac(0.25 + frame * 0.0004)), mid);
        drop((int) (len * frac(0.75 - frame * 0.0004)), mid);
        for (int k = 0; k < 4; k++) drop((int) (len * frac(0.125 + k * 0.25 + frame * 0.0007 * (k % 2 == 0 ? 1 : -1))), high * 0.7);
        for (int step = 0; step < 2; step++) {
            double[] tmp = waterA;
            for (int i = 1; i < len - 1; i++) {
                double v = (waterA[i - 1] + waterA[i + 1]) - waterB[i];
                waterB[i] = v - v / 16.0; // damping
            }
            waterA = waterB;
            waterB = tmp;
        }
        for (int i = 0; i < len; i++) {
            double h = waterA[i];
            double v = Math.min(1, Math.abs(h) * 2);
            int[] c = gradient(Math.max(0, Math.min(0.999, 0.5 + h * 0.5)));
            set(work, i, (float) (c[0] * v), (float) (c[1] * v), (float) (c[2] * v));
        }
    }

    private void drop(int at, double height) {
        if (height <= 0.02 || at < 1 || at >= waterA.length - 1) return;
        waterA[at] = Math.max(-1.5, Math.min(1.5, waterA[at] + height * 0.4));
    }

    /** LedFx Real Strobe: the whole strip flashes a gradient colour on beats, white strobes on hits. */
    private void realStrobe(int len) {
        if (realBass.length != len * 3) { realBass = new float[len * 3]; realFlash = new float[len * 3]; }
        for (int i = 0; i < realBass.length; i++) { realBass[i] *= 0.82f; realFlash[i] *= 0.6f; }
        if (beat) {
            int[] c = gradient((beatCount % 10) / 10.0);
            for (int i = 0; i < len; i++) set(realBass, i, c[0], c[1], c[2]);
        }
        if (onset && !beat) {
            int w = Math.max(1, Math.min(len, len / 6));
            int at = len > w ? rnd.nextInt(len - w) : 0;
            for (int i = at; i < at + w; i++) set(realFlash, i, 255, 255, 255);
        }
        for (int i = 0; i < len * 3; i++) work[i] = realBass[i] + realFlash[i];
    }

    /** LedFx Bar: a bar that bounces from one end to the other on every beat. */
    private void bar(int len) {
        double osc = Math.min(1, (frame - lastBeatFrame) / Math.max(10, beatInterval));
        double x = 0.5 * Math.sin(Math.PI * (osc - 0.5)) + 0.5; // ease in-out
        double barLen = 0.3;
        x = x * (1 - barLen);
        double start = barPhase == 0 ? x : 1 - (x + barLen), end = start + barLen;
        int[] c = gradient(barColor);
        double v = Math.min(1, 0.25 + presence());
        if (silent) v = 0;
        for (int i = (int) (start * len); i < Math.min(len, (int) Math.ceil(end * len)); i++) {
            set(work, i, (float) (c[0] * v), (float) (c[1] * v), (float) (c[2] * v));
        }
    }

    /** LedFx Scan: a block of light runs back and forth, faster and brighter with the bass. */
    private void scan(int len) {
        int width = Math.max(1, len / 6);
        scanPos += scanDir * (0.2 + bass * 3.0) * len / 150.0;
        if (scanPos > len - width) { scanPos = len - width; scanDir = -1; }
        if (scanPos < 0) { scanPos = 0; scanDir = 1; }
        int[] c = gradient(scanPos / Math.max(1, len - width));
        double v = silent ? 0 : Math.min(1, 0.3 * presence() + bass);
        for (int i = (int) scanPos; i < Math.min(len, (int) scanPos + width); i++) {
            set(work, i, (float) (c[0] * v), (float) (c[1] * v), (float) (c[2] * v));
        }
    }

    /** LedFx Hierarchy: shows the colour of the strongest part of the sound (bass first, then mids, then highs). */
    private void hierarchy(int len) {
        int[] cl = gradient(0), cm = gradient(0.5), ch = gradient(0.999);
        if (bass > 0.35) {
            hierColor = cl;
            hierPower = bass;
            lastLowFrame = frame;
        } else if (frame - lastLowFrame > 15) {
            if (mid > 0.3) {
                hierColor = cm;
                hierPower = mid;
                lastMidFrame = frame;
            } else if (frame - lastMidFrame > 15) {
                hierColor = ch;
                hierPower = high;
            }
        }
        double v = silent ? 0 : Math.min(1, Math.pow(hierPower, 0.6));
        for (int i = 0; i < len; i++) set(work, i, (float) (hierColor[0] * v), (float) (hierColor[1] * v), (float) (hierColor[2] * v));
    }

    /** LedFx Crawler: stretched colour patterns that crawl along, faster with the bass. */
    private void crawler(int len) {
        animTime += 0.004 + bass * 0.03;
        double t1 = frac(animTime * 0.7), t2 = frac(animTime * 1.3), t3 = frac(animTime * 1.3 + bass * 0.2);
        double p = presence();
        for (int i = 0; i < len; i++) {
            double h = (i + t3 * len) / len * 1.5;
            h = (h % 0.15) + pos(i, len) + Math.sin(2 * Math.PI * t1);
            double v = sin01(h + t2);
            v = v * v;
            int[] c = hsv(h * 360, 1, v * p);
            set(work, i, c[0], c[1], c[2]);
        }
    }

    /** Per-pixel exponential filter (LedFx's pixel smoothing): fast rise, slower fall. */
    private void pixelFilter(int len, float rise, float fall) {
        if (filt.length != len * 3) filt = new float[len * 3];
        for (int i = 0; i < len * 3; i++) {
            float a = work[i] > filt[i] ? rise : fall;
            filt[i] += (work[i] - filt[i]) * a;
            work[i] = filt[i];
        }
    }


    // ---------------------------------------------------------------- LedSync effects

    // particles shared by Fireworks and Meteors: position and speed in strip lengths, colour, life 1..0
    private static final int MAX_P = 160;
    private final double[] pPos = new double[MAX_P], pVel = new double[MAX_P], pLife = new double[MAX_P], pFade = new double[MAX_P];
    private final int[] pColor = new int[MAX_P];
    private final boolean[] pRocket = new boolean[MAX_P];
    private int pCount;
    private float[] trail = new float[0];

    private void spawn(double pos, double vel, int rgb, double fade, boolean rocket) {
        if (pCount >= MAX_P) return;
        pPos[pCount] = pos; pVel[pCount] = vel; pColor[pCount] = rgb; pLife[pCount] = 1; pFade[pCount] = fade; pRocket[pCount] = rocket;
        pCount++;
    }

    private static int pack(int[] c) {
        return (c[0] << 16) | (c[1] << 8) | c[2];
    }

    /** Draws a soft dot (about 1.5 LEDs wide) at pos 0..1, adding to what is there. */
    private void dot(float[] px, int len, double pos, int rgb, double v) {
        double f = pos * (len - 1);
        int i = (int) Math.floor(f);
        double t = f - i;
        for (int k = 0; k < 2; k++) {
            int at = i + k;
            if (at < 0 || at >= len) continue;
            double w = (k == 0 ? 1 - t : t) * v;
            px[at * 3] = Math.min(255, px[at * 3] + (float) (((rgb >> 16) & 255) * w));
            px[at * 3 + 1] = Math.min(255, px[at * 3 + 1] + (float) (((rgb >> 8) & 255) * w));
            px[at * 3 + 2] = Math.min(255, px[at * 3 + 2] + (float) ((rgb & 255) * w));
        }
    }

    /** Steps every particle; rockets that run out of life burst into sparks. Faded ones are removed. */
    private void stepParticles(double gravity) {
        int alive = 0;
        int born = pCount;
        for (int k = 0; k < born; k++) {
            pPos[k] += pVel[k];
            pVel[k] = pVel[k] * 0.97 - gravity;
            pLife[k] -= pFade[k];
            if (pRocket[k] && (pVel[k] <= 0.002 || pLife[k] <= 0)) {
                int n = 10 + rnd.nextInt(10);
                double hue = rnd.nextDouble();
                for (int s = 0; s < n && pCount < MAX_P; s++) {
                    int[] c = gradient(hue + rnd.nextDouble() * 0.15);
                    double v = (rnd.nextDouble() - 0.5) * 0.03;
                    spawn(pPos[k], v, pack(c), 0.02 + rnd.nextDouble() * 0.02, false);
                }
                pLife[k] = 0;
            }
        }
        for (int k = 0; k < pCount; k++) {
            if (pLife[k] > 0 && pPos[k] > -0.05 && pPos[k] < 1.05) {
                pPos[alive] = pPos[k]; pVel[alive] = pVel[k]; pLife[alive] = pLife[k]; pFade[alive] = pFade[k];
                pColor[alive] = pColor[k]; pRocket[alive] = pRocket[k];
                alive++;
            }
        }
        pCount = alive;
    }

    /** Fireworks: each bass hit launches a rocket from the start; it slows down and bursts into coloured sparks. */
    private void fireworks(int len) {
        if (trail.length != len * 3) trail = new float[len * 3];
        if (beat && !silent) {
            double height = 0.35 + 0.6 * Math.max(bass, rnd.nextDouble() * 0.6);
            spawn(0, 0.02 + 0.03 * height, 0xFFE0B0, 0.01, true);   // tops out at about 0.35-0.95 of the strip
        }
        if (onset && !beat && !silent && high > 0.5 && rnd.nextDouble() < 0.3) {
            spawn(0.3 + rnd.nextDouble() * 0.6, 0, 0xFFFFFF, 0.08, false);   // little crackle on the hi-hats
        }
        stepParticles(0.0006);
        for (int i = 0; i < trail.length; i++) trail[i] *= 0.82f;
        for (int k = 0; k < pCount; k++) {
            double v = pRocket[k] ? 0.8 : pLife[k] * pLife[k];
            dot(trail, len, pPos[k], pColor[k], v);
        }
        System.arraycopy(trail, 0, work, 0, len * 3);
    }

    /** Meteors: onsets shoot comets with long fading tails; louder hits are faster and brighter. */
    private void meteor(int len) {
        if (trail.length != len * 3) trail = new float[len * 3];
        if (onset && !silent && pCount < 12) {
            int[] c = gradient(beat ? (beatCount % 6) / 6.0 : 0.5 + rnd.nextDouble() * 0.5);
            spawn(0, 0.008 + 0.025 * Math.max(bass, vol), pack(c), 0.004, false);
        }
        int alive = 0;
        for (int k = 0; k < pCount; k++) {
            pPos[k] += pVel[k];
            pLife[k] -= pFade[k];
            if (pPos[k] < 1.05 && pLife[k] > 0) {
                pPos[alive] = pPos[k]; pVel[alive] = pVel[k]; pLife[alive] = pLife[k]; pFade[alive] = pFade[k]; pColor[alive] = pColor[k];
                pRocket[alive] = false;
                alive++;
            }
        }
        pCount = alive;
        float decay = (float) (0.80 + 0.12 * (1 - bass));   // shorter tails on heavy bass, longer in calm parts
        for (int i = 0; i < trail.length; i++) trail[i] *= decay;
        for (int k = 0; k < pCount; k++) {
            dot(trail, len, pPos[k], pColor[k], 1);
            if (rnd.nextDouble() < 0.15) dot(trail, len, Math.max(0, pPos[k] - rnd.nextDouble() * 0.1), 0xFFFFFF, 0.3);
        }
        System.arraycopy(trail, 0, work, 0, len * 3);
    }

    // Beat ripples: up to 8 rings expanding from the origin
    private final double[] ringPos = new double[8], ringAmp = new double[8], ringCol = new double[8];
    private int ringNext;

    /** Beat ripples: every beat sends a ring of colour outward from the origin (the centre when mirrored). */
    private void ripple(int len) {
        boolean step = bpmSure ? bpmTick : beat;
        if (step && !silent) {
            ringPos[ringNext] = 0;
            ringAmp[ringNext] = 0.7 + 0.3 * bass;
            ringCol[ringNext] = ((bpmSure ? bpmIndex : beatCount) % 6) / 6.0;
            ringNext = (ringNext + 1) % ringPos.length;
        }
        double speed = bpmSure && beatInterval > 0 ? 1.0 / Math.max(15, beatInterval * 1.6) : 0.025;
        double width = 0.07 + 0.08 * mid;
        double base = 0.08 * presence();
        int[] bg = gradient(0.75);
        for (int i = 0; i < len; i++) set(work, i, (float) (bg[0] * base), (float) (bg[1] * base), (float) (bg[2] * base));
        for (int r = 0; r < ringPos.length; r++) {
            if (ringAmp[r] <= 0.01) continue;
            int[] c = gradient(ringCol[r]);
            for (int i = 0; i < len; i++) {
                double d = Math.abs(pos(i, len) - ringPos[r]) / width;
                if (d >= 1) continue;
                double v = ringAmp[r] * (1 - d * d);
                work[i * 3] = Math.min(255, work[i * 3] + (float) (c[0] * v));
                work[i * 3 + 1] = Math.min(255, work[i * 3 + 1] + (float) (c[1] * v));
                work[i * 3 + 2] = Math.min(255, work[i * 3 + 2] + (float) (c[2] * v));
            }
            ringPos[r] += speed;
            ringAmp[r] *= 0.975;
            if (ringPos[r] > 1 + width) ringAmp[r] = 0;
        }
    }

    private float[] star = new float[0], starHue = new float[0];

    /** Starry sky: a dim gradient night with stars that light up on the highs and twinkle out. */
    private void twinkle(int len) {
        if (star.length != len) { star = new float[len]; starHue = new float[len]; }
        double pres = presence();
        int births = (int) Math.floor((0.001 + high * high * 0.012 + (onset ? 0.015 : 0)) * len + rnd.nextDouble());
        if (silent) births = 0;
        for (int k = 0; k < births; k++) {
            int at = rnd.nextInt(len);
            if (star[at] < 0.3f) { star[at] = (float) (0.8 + 0.2 * rnd.nextDouble()); starHue[at] = (float) rnd.nextDouble(); }
        }
        for (int i = 0; i < len; i++) {
            int[] bg = gradient(pos(i, len) * 0.5 + animTime * 0.02);
            double night = 0.12 * pres;
            float s = star[i];
            double tw = s * (0.75 + 0.25 * Math.sin(frame * 0.4 + i));   // gentle shimmer while it fades
            int[] sc = gradient(starHue[i]);
            // stars are mostly white with a hint of the gradient
            float r = (float) (bg[0] * night + (255 * 0.6 + sc[0] * 0.4) * tw);
            float g = (float) (bg[1] * night + (255 * 0.6 + sc[1] * 0.4) * tw);
            float b = (float) (bg[2] * night + (255 * 0.6 + sc[2] * 0.4) * tw);
            set(work, i, r, g, b);
            star[i] = s * 0.95f;
        }
        animTime += 0.02;
    }

    private double breathLevel, breathPhase;

    /** Breathe: the gradient slowly flows and the whole light breathes with the average volume, no flashing. */
    private void breathe(int len) {
        breathLevel += (Math.max(vol, bass * 0.8) - breathLevel) * 0.03;   // ~0.7 s to follow the song
        double rate = bpmSure ? 1.0 / Math.max(30, beatInterval * 4) : 0.006; // one breath per bar when the tempo is known
        breathPhase = frac(breathPhase + rate);
        double v = Math.min(1, presence() * 2) * (0.25 + 0.75 * breathLevel) * (0.65 + 0.35 * sin01(breathPhase));
        double drift = frame * 0.0008;
        for (int i = 0; i < len; i++) {
            int[] c = gradient(pos(i, len) * 0.6 + drift);
            set(work, i, (float) (c[0] * v), (float) (c[1] * v), (float) (c[2] * v));
        }
    }

    private double heartA, heartB;
    private int heartDelay = -1;

    /** Heartbeat: every beat gives a strong pulse followed by a softer one, spreading from the centre. */
    private void heartbeat(int len) {
        boolean step = bpmSure ? bpmTick : beat;
        if (step && !silent) { heartA = 1; heartDelay = 9; }   // the second "dub" 180 ms later
        if (heartDelay > 0 && --heartDelay == 0) heartB = 0.65;
        heartA *= 0.9;
        heartB *= 0.9;
        double v = Math.max(heartA, heartB) * Math.min(1, presence() * 3);
        double reach = 0.35 + 0.65 * v;   // stronger beats light more of the strip
        int[] c = gradient(0);
        int[] edge = gradient(0.3);
        double base = 0.05 * presence();
        for (int i = 0; i < len; i++) {
            double d = Math.abs(pos(i, len) - 0.5) * 2;   // 0 centre, 1 ends
            double k = d < reach ? 1 - d / reach : 0;
            double lvl = v * (0.3 + 0.7 * k);
            set(work, i, (float) (c[0] * lvl * (1 - d) + edge[0] * lvl * d + c[0] * base),
                    (float) (c[1] * lvl * (1 - d) + edge[1] * lvl * d + c[1] * base),
                    (float) (c[2] * lvl * (1 - d) + edge[2] * lvl * d + c[2] * base));
        }
    }

    private double kaleidoPos, kaleidoDir = 1, kaleidoSpeed;

    /** Kaleidoscope: mirrored gradient slices that spin with the mids and turn around on strong beats. */
    private void kaleido(int len) {
        if (beat && bass > 0.7 && rnd.nextDouble() < 0.35) kaleidoDir = -kaleidoDir;
        kaleidoSpeed += ((0.002 + 0.02 * mid) * kaleidoDir - kaleidoSpeed) * 0.15;
        kaleidoPos += kaleidoSpeed;
        int slices = len >= 60 ? 6 : (len >= 20 ? 4 : 2);
        double pres = Math.min(1, presence() * 1.8);
        for (int i = 0; i < len; i++) {
            double x = pos(i, len) * slices;
            int sl = (int) Math.min(slices - 1, Math.floor(x));
            double t = x - sl;
            if (sl % 2 == 1) t = 1 - t;   // every other slice is mirrored
            double v = pres * (0.55 + 0.45 * Math.max(bass, Math.pow(1 - Math.abs(t - 0.5) * 2, 2)));
            int[] c = gradient(t * 0.5 + kaleidoPos);
            set(work, i, (float) (c[0] * v), (float) (c[1] * v), (float) (c[2] * v));
        }
    }

    /** BPM Sweep: a bright band crosses the whole light once per beat, back and forth, locked to the tempo. */
    private void bpmSweep(int len) {
        double ph = bpmSure ? bpmPhase : Math.min(1, (frame - lastBeatFrame) / Math.max(10, beatInterval));
        long idx = bpmSure ? bpmIndex : beatCount;
        double eased = 0.5 - 0.5 * Math.cos(Math.PI * ph);
        double at = idx % 2 == 0 ? eased : 1 - eased;
        double width = Math.max(1.5 / len, 0.22);
        int[] c = gradient(((idx / 2) % 6) / 6.0);
        double pres = Math.min(1, presence() * 3);
        for (int i = 0; i < len; i++) {
            double d = Math.abs(pos(i, len) - at) / width;
            double v = d < 1 ? (1 - d) * (1 - d) : 0;
            v = (v + 0.08) * pres;   // faint glow everywhere so it never goes fully dark mid-song
            set(work, i, (float) (c[0] * v), (float) (c[1] * v), (float) (c[2] * v));
        }
    }

    /** Colour of an effect at position t (0..1) for the on-screen visualiser: the gradient, or the chosen hue for Bass pulse. */
    /** Effects with their own fixed colours, which "colours on the beat" does not change. */
    static boolean followsBeatColors(int effect) {
        switch (effect) {
            case MELT: case VU: case SPECTRUM: case BLADE: case ENERGY2: case FIRE: case LAVA: case MARCHING: case CRAWLER:
                return false;
            default:
                return true;
        }
    }

    static int previewColor(int effect, double t) {
        if (effect == PULSE) {
            int[] c = hsv(Tuning.hue, 1, 1);
            return (c[0] << 16) | (c[1] << 8) | c[2];
        }
        int[] stops = GRADIENTS[Math.max(0, Math.min(GRADIENTS.length - 1, Tuning.gradient))];
        double f = Math.max(0, Math.min(1, t)) * (stops.length - 1);
        int i = Math.min(stops.length - 2, (int) f);
        double u = f - i;
        int a = stops[i], b = stops[i + 1];
        return ((int) Math.round(((a >> 16) & 255) * (1 - u) + ((b >> 16) & 255) * u) << 16)
                | ((int) Math.round(((a >> 8) & 255) * (1 - u) + ((b >> 8) & 255) * u) << 8)
                | (int) Math.round((a & 255) * (1 - u) + (b & 255) * u);
    }

    // ---------------------------------------------------------------- helpers

    private int[] gradient(double pos) {
        int[] stops = GRADIENTS[Math.max(0, Math.min(GRADIENTS.length - 1, Tuning.gradient))];
        double x = frac(pos + rollOffset + colorShift);
        double f = x * (stops.length - 1);
        int i = Math.min(stops.length - 2, (int) f);
        double t = f - i;
        int a = stops[i], b = stops[i + 1];
        return new int[]{
                (int) Math.round(((a >> 16) & 255) * (1 - t) + ((b >> 16) & 255) * t),
                (int) Math.round(((a >> 8) & 255) * (1 - t) + ((b >> 8) & 255) * t),
                (int) Math.round((a & 255) * (1 - t) + (b & 255) * t)};
    }

    private static void blur(float[] px, int len, int radius) {
        float[] tmp = new float[px.length];
        for (int pass = 0; pass < 2; pass++) {
            for (int ch = 0; ch < 3; ch++) {
                float sum = 0;
                int count = 0;
                for (int i = -radius; i < len + radius; i++) {
                    int add = i + radius, rem = i - radius - 1;
                    if (add >= 0 && add < len) { sum += px[add * 3 + ch]; count++; }
                    if (rem >= 0 && rem < len) { sum -= px[rem * 3 + ch]; count--; }
                    if (i >= 0 && i < len) tmp[i * 3 + ch] = count > 0 ? sum / count : 0;
                }
            }
            System.arraycopy(tmp, 0, px, 0, len * 3);
        }
    }

    private static double sumDb(double[] db, int from, int to) {
        double p = 0;
        for (int i = from; i <= to; i++) p += Math.pow(10, db[i] / 10);
        return 10 * Math.log10(p + 1e-14);
    }

    private double track(double ref, double db) {
        if (silent) return ref;
        return db > ref ? db : Math.max(REF_MIN_DB, ref - REF_FALL_DB);
    }

    /** 0..1: how close the level is to its recent peak, with a punchy curve and noise gate. */
    private static double level(double db, double ref, double gainDb) {
        return level(db, ref, gainDb, 0.5);
    }

    private static double level(double db, double ref, double gainDb, double rangeScale) {
        if (db < FLOOR_DB) return 0;
        double range = Math.max(6, Tuning.rangeDb * rangeScale);
        double x = (db - (ref - range)) / range;
        x = x < 0 ? 0 : (x > 1 ? 1 : x);
        // noise gate on the linear value (gentle), then a punchy curve
        double g = Math.max(0, Math.min(0.9, Tuning.gate / 255.0));
        x = x <= g ? 0 : (x - g) / (1 - g);
        x = x * x;
        // the bass/mid/treble sliders scale the result instead of shifting it into saturation
        return Math.min(1, x * Math.pow(10, gainDb / 20.0));
    }

    /**
     * Automatic balance between lows, mids and highs: each one's long-term average (~4 s) is pulled
     * towards the same target, so all three colours show up whatever the mix of the song.
     */
    private final double[] balanceAvg = {0.3, 0.3, 0.3};

    private double balance(int group, double raw) {
        balanceAvg[group] += (raw - balanceAvg[group]) * 0.005;
        double factor = Math.max(0.7, Math.min(3.0, 0.35 / Math.max(0.02, balanceAvg[group])));
        return Math.min(1, raw * factor);
    }

    private static double gain(double v, double db) {
        return Math.min(1, v * Math.pow(10, db / 20.0));
    }

    private static double smooth(double cur, double target) {
        double decay = Math.max(0.3, Math.min(0.97, Tuning.decay));
        return target >= cur ? target : cur * decay + target * (1 - decay);
    }

    private static double log2(double v) {
        return Math.log(v) / Math.log(2);
    }

    private static double frac(double v) {
        return v - Math.floor(v);
    }

    private static double sin01(double x) {
        return (Math.sin(2 * Math.PI * x) + 1) / 2;
    }

    static int[] hsv(double hueDeg, double s, double v) {
        double h = ((hueDeg % 360) + 360) % 360 / 60.0;
        int i = (int) h;
        double f = h - i, p = v * (1 - s), q = v * (1 - s * f), t = v * (1 - s * (1 - f));
        double r, g, b;
        switch (i) {
            case 0: r = v; g = t; b = p; break;
            case 1: r = q; g = v; b = p; break;
            case 2: r = p; g = v; b = t; break;
            case 3: r = p; g = q; b = v; break;
            case 4: r = t; g = p; b = v; break;
            default: r = v; g = p; b = q; break;
        }
        return new int[]{(int) Math.round(r * 255), (int) Math.round(g * 255), (int) Math.round(b * 255)};
    }

    private static void set(float[] px, int i, float r, float g, float b) {
        px[i * 3] = r;
        px[i * 3 + 1] = g;
        px[i * 3 + 2] = b;
    }

    private static byte toByte(float v) {
        return (byte) (v <= 0 ? 0 : (v >= 255 ? 255 : Math.round(v)));
    }
}

// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 LedSync contributors
package com.ledsync.phone;

/**
 * Finds the "drop" in dance music: the bass and kick go away for a while (a build-up or a breakdown), the
 * music keeps playing and often grows, then the bass comes back all at once. Runs at 50 frames per second.
 * <ul>
 * <li>Reference: the usual bass level of the song, a slow average (~12 s) that stops following while the
 *     bass is missing, so the build-up is measured against the part before it.</li>
 * <li>Build-up: the bass stays at least {@value #GAP_DB} dB under the reference for more than 2 s while the
 *     music is still playing. Progress (0..1) grows with its length and with how much the highs and the
 *     volume rose since it started (risers, snare rolls).</li>
 * <li>Drop: after a build-up the bass jumps back to around the reference, at least {@value #JUMP_DB} dB
 *     above both its level during the build-up and its own last second. A slow fade-in of the bass, or bass
 *     after a pause between songs, does not count.</li>
 * </ul>
 * Pure Java, tested on a desktop JVM (tools/jvm-tests/DropTest.java).
 */
final class DropDetector {
    static final int NORMAL = 0, BUILD = 1, DROP = 2;

    private static final double GAP_DB = 6, JUMP_DB = 8, RETURN_DB = 3;
    private static final int MIN_GAP = 100;        // 2 s of missing bass before a drop can happen
    private static final int WARMUP = 400;         // 8 s of music before the reference is trusted
    private static final int DROP_FRAMES = 150;    // the drop "lasts" 3 s for the lights
    private static final int COOLDOWN = 750;       // at most one drop every 15 s

    /** NORMAL, BUILD or DROP. */
    volatile int state;
    /** 0..1 during a build-up: how close the drop probably is. */
    volatile double progress;
    /** Frames since the last drop (large when there was none). */
    volatile int sinceDrop = 100000;
    /** Number of drops found since the start, for tests and the status line. */
    volatile int count;
    /**
     * Number of "comebacks": every drop, plus the smaller ones that real songs have far more often, the bass
     * back with a punch after a short break (a bar or two without bass, at least 1 s). Used by effects that
     * want a big moment more often than a full build-up and drop (the word clock lights up entirely).
     */
    volatile int lifts;

    private static final double LIFT_GAP_DB = 8, LIFT_JUMP_DB = 8, FLOOR_DB = 25;
    private static final int LIFT_WARMUP = 200, LIFT_COOLDOWN = 750, BACK_FRAMES = 1;
    /**
     * Only music with a steady beat has drops: the tempo tracker must have been this sure while the bass was
     * there (ambient, drones and free-time music swell and fade their bass, which looked like random drops).
     */
    private static final double MIN_BEAT_CONFIDENCE = 0.40;
    /** How long the bass must be gone, in bars of 4 beats: a fill of a bar or two is not a drop. */
    private static final double DROP_BARS = 3, LIFT_BARS = 1.5;
    private double bassMid, beatConf, beatBpm;
    private int liftGap, backFrames, sinceLift = 100000;

    private double bassFast, bassShort, bassRef, highShort, volShort;
    private double gapBassSum, gapHighStart, gapVolStart;
    private int gapFrames, musicFrames, silentFrames;
    private boolean primed;

    /** Frames (50 per second) for this many bars at the tempo heard before the gap; 2.2 s per bar if unknown. */
    private int barFrames(double bars) {
        double bar = beatBpm >= 60 ? 4 * 60.0 / beatBpm : 2.2;
        return (int) Math.round(bars * bar * 50);
    }

    /**
     * @param bandDb     the 16 GEQ band levels in dB of this frame
     * @param volDb      the frame volume in dBFS
     * @param bpm        the tempo tracker's tempo (0 if none)
     * @param confidence the tempo tracker's confidence, 0..1
     */
    void process(double[] bandDb, double volDb, boolean silent, double bpm, double confidence) {
        sinceDrop++;
        sinceLift++;
        if (state == DROP && sinceDrop >= DROP_FRAMES) state = NORMAL;
        if (silent) {
            // a pause (end of a song): start over, the next song's bass is not a drop
            if (++silentFrames > 50) { primed = false; musicFrames = 0; endGap(); liftGap = 0; backFrames = 0; }
            progress *= 0.95;
            return;
        }
        silentFrames = 0;
        double bass = sumDb(bandDb, 0, 2), high = sumDb(bandDb, 11, 15);
        if (!primed) {
            bassFast = bassShort = bassMid = bassRef = bass;
            highShort = high;
            volShort = volDb;
            primed = true;
        }
        // a bar without bass reads -90 dB: the averages would need seconds to climb back from there, which
        // made the end of a short break look like a long gap (and a late, false drop). Floor it under the usual level.
        bass = Math.max(bass, bassRef - FLOOR_DB);
        bassFast += (bass - bassFast) * 0.4;       // ~50 ms
        bassShort += (bass - bassShort) * 0.02;    // ~1 s
        bassMid += (bass - bassMid) * 0.08;        // ~250 ms: rides over the gaps between kicks
        highShort += (high - highShort) * 0.02;
        volShort += (volDb - volShort) * 0.02;
        musicFrames++;

        backFrames = bassFast > bassRef - RETURN_DB ? backFrames + 1 : 0;
        // the beat as it was while the bass played: the tracker may lose it during a break
        if (gapFrames == 0 && liftGap == 0) {
            beatConf += (confidence - beatConf) * 0.05;
            if (confidence > 0.3 && bpm > 0) beatBpm = bpm;
        }
        boolean rhythmic = beatConf >= MIN_BEAT_CONFIDENCE;
        // comeback: the bass gone for at least 1 s, then suddenly back near its usual level. bassMid lags
        // ~250 ms, so it is still low on a sudden return but follows a slow swell of the song.
        if (liftGap > 0 && backFrames > 0) {
            if (rhythmic && liftGap >= barFrames(LIFT_BARS) && sinceLift > LIFT_COOLDOWN && bassFast - bassMid > LIFT_JUMP_DB) {
                lifts++;
                sinceLift = 0;
            }
            liftGap = 0;
        } else if (musicFrames > LIFT_WARMUP && bassMid < bassRef - LIFT_GAP_DB) liftGap++;
        else if (bassMid > bassRef - LIFT_GAP_DB + 2) liftGap = 0;

        boolean missing = musicFrames > WARMUP && bassShort < bassRef - GAP_DB;
        if (gapFrames > 0 || missing) {
            if (gapFrames == 0) { gapHighStart = highShort; gapVolStart = volShort; gapBassSum = 0; }
            // the drop: the bass is suddenly back after a long enough gap. bassShort lags ~1 s behind, so
            // it is still near the gap level on a sudden return but close to bassFast on a slow fade-in
            double gapBass = gapBassSum / Math.max(1, gapFrames);
            if (rhythmic && gapFrames >= Math.max(MIN_GAP, barFrames(DROP_BARS)) && sinceDrop > COOLDOWN && bassFast > bassRef - RETURN_DB
                    && bassFast - Math.max(gapBass, bassShort) > JUMP_DB) {
                state = DROP;
                sinceDrop = 0;
                count++;
                if (sinceLift > 25) { lifts++; sinceLift = 0; }   // a drop is always a comeback too
                endGap();
                bassShort = bassFast;
                return;
            }
            if (bassShort > bassRef - RETURN_DB || backFrames >= BACK_FRAMES) {   // the bass is back without a drop
                endGap();
            } else {
                gapFrames++;
                gapBassSum += bassFast;
                // after 30 s the reference starts to forget, so a quiet song without bass leaves this state
                if (gapFrames > 1500) bassRef += (bassShort - bassRef) * 0.001;
                if (gapFrames >= MIN_GAP && rhythmic) {
                    double rise = Math.max(highShort - gapHighStart, volShort - gapVolStart);
                    double p = 0.5 * Math.min(1, (gapFrames - MIN_GAP) / 600.0) + 0.5 * clamp01(rise / 8.0);
                    progress += (p - progress) * 0.05;
                    if (state != DROP) state = BUILD;
                }
            }
        } else {
            bassRef += (bassShort - bassRef) * 0.0017;   // ~12 s
            if (bassShort > bassRef) bassRef += (bassShort - bassRef) * 0.01; // rises faster than it falls
        }
        if (state != BUILD) progress *= 0.9;
    }

    /** True for 3 s after a drop or a comeback, for the status line. */
    boolean liftRecent() {
        return sinceLift < DROP_FRAMES;
    }

    private void endGap() {
        gapFrames = 0;
        if (state == BUILD) state = NORMAL;
    }

    private static double sumDb(double[] db, int from, int to) {
        double p = 0;
        for (int i = from; i <= to; i++) p += Math.pow(10, db[i] / 10);
        return 10 * Math.log10(p + 1e-14);
    }

    private static double clamp01(double v) {
        return v < 0 ? 0 : (v > 1 ? 1 : v);
    }
}

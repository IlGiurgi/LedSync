package com.ledsync.phone;
import java.io.*;
import java.util.Random;
/** Writes samples, packets and pixels of every effect for a deterministic 30 s signal. */
public final class Golden {
    static final int FRAMES = 1500, BLOCK = 960;
    public static void main(String[] a) throws Exception {
        DataOutputStream out = new DataOutputStream(new BufferedOutputStream(new FileOutputStream(a[0])));
        int config = Integer.parseInt(a[1]);
        if (config == 1) { Tuning.mirror = false; Tuning.blur = 0; Tuning.additive = false; Tuning.beatColors = true; Tuning.gradient = 1; Tuning.roll = 3;
            Tuning.bassDb = 3; Tuning.trebleDb = -2; Tuning.gate = 20; Tuning.decay = 0.85; Tuning.rangeDb = 30; Tuning.scrollSpeed = 5; }
        int n = config == 1 ? 37 : 60;
        Random noise = new Random(1234);
        AudioAnalyzer an = new AudioAnalyzer(48000);
        DirectEffects[] fx = new DirectEffects[36 + 4];
        for (int e = 0; e < fx.length; e++) {
            fx[e] = new DirectEffects();
            java.lang.reflect.Field f = DirectEffects.class.getDeclaredField("rnd");
            f.setAccessible(true);
            ((Random) f.get(fx[e])).setSeed(42 + e);
        }
        int[] matrixFx = {DirectEffects.EQUALIZER, DirectEffects.BANDS, DirectEffects.FIRE, DirectEffects.ENERGY};
        short[] s = new short[BLOCK];
        byte[] pkt = new byte[44];
        byte[] px = new byte[200 * 3];
        double phase = 0, bassPh = 0;
        for (int f = 0; f < FRAMES; f++) {
            for (int i = 0; i < BLOCK; i++) {
                long t = (long) f * BLOCK + i;
                double sec = t / 48000.0;
                double v = 0;
                boolean quiet = (sec > 8 && sec < 10) || sec > 27;
                if (!quiet) {
                    double bt = (sec * 2.05) % 1.0;                       // ~123 bpm
                    v += 0.6 * Math.exp(-bt * 18) * Math.sin(2 * Math.PI * (50 + 80 * Math.exp(-bt * 30)) * bt);
                    double hh = (sec * 4.1 + 0.5) % 1.0;
                    v += 0.15 * Math.exp(-hh * 60) * (noise.nextDouble() * 2 - 1);
                    bassPh += 2 * Math.PI * (55 + 20 * Math.floor(sec % 4)) / 48000;
                    v += 0.2 * Math.sin(bassPh) * (sec > 15 ? 1 : 0.3);
                    phase += 2 * Math.PI * (440 + 300 * Math.sin(sec * 0.7)) / 48000;
                    v += 0.12 * Math.sin(phase) * (0.5 + 0.5 * Math.sin(sec * 3));
                    v += 0.01 * (noise.nextDouble() * 2 - 1);
                }
                s[i] = (short) Math.max(-32768, Math.min(32767, Math.round(v * 20000)));
                out.writeShort(s[i]);
            }
            an.process(s, BLOCK, pkt);
            out.write(pkt);
            for (int e = 0; e < fx.length; e++) {
                fx[e].update(an);
                if (e < 36) { fx[e].render(e, n, 200, px); out.write(px, 0, n * 3); }
                else { fx[e].renderMatrix(matrixFx[e - 36], 114, 11, 200, px); out.write(px, 0, 114 * 3); }
            }
        }
        out.close();
    }
}

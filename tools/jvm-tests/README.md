Desktop JVM checks for the audio analysis and effects (no device needed). They are plain `main` programs.
Compile against an android.jar for the few framework types, e.g.:

    javac -cp android-34.jar -d out app/src/main/java/com/ledsync/phone/{AudioAnalyzer,DirectEffects,Tuning}.java tools/jvm-tests/AllEffectsTest.java
    java -cp out AllEffectsTest

`Matrix2DTest` renders every native 2D matrix effect on an 11x10 word clock into a PNG (argument: output file).

`WordsTest` checks the time words of "Words on the beat" against the Italian word clock.
`ClockTimeOnlyTest` checks the word clock "only the time" switch: only time letters and minute dots light, everything on a drop (argument: PNG).
`WordsDropTest` fakes a drop on the word clock and checks the whole face lights up, then goes back to the words (argument: PNG timeline).

`YeelightModesTest` runs a fake Yeelight on 127.0.0.1:55443 (compile it with `YeelightLink.java`).

`LightChainTest` joins strip + lamp + strip into one strip and checks the effect travels across them (argument: PNG timeline).

`DropTest` plays a synthetic dance track with a build-up and a drop (plus a slow fade-in, a pause and a
steady 3-minute mix that must give no drops); compile it with `DropDetector.java` and `BeatTracker.java`.

`DelayCalibratorTest` simulates the automatic Bluetooth delay measurement (delays 0-700 ms, noise, echo, music):

    javac -cp android-34.jar -d out -sourcepath app/src/main/java app/src/main/java/com/ledsync/phone/DelayCalibrator.java tools/jvm-tests/DelayCalibrator*.java
    java -cp out:android-34.jar DelayCalibratorTest

`RealMusicDrops` and `CutBass` check the drop detection on real music: a folder of raw 48 kHz mono s16le clips
(`NNN.s16`) plus `index.tsv` (`NNN<TAB>bpm<TAB>genre`), e.g. the 30 s clips of the Hugging Face dataset
TruongScotl/electronic_music_generating converted with ffmpeg. `RealMusicDrops <folder> [v]` lists every drop (D)
and comeback (c) found in the untouched clips: these are mostly false alarms, there should be very few.
`CutBass <folder> [v] [bars]` removes the bass of the rhythmic clips for 1, 2, 4 and 8 bars and lets it back in
at once: 1 bar (a fill) must give nothing, 2 bars a comeback, 4 or more a drop, right at the return.
2026-12-19, 380 clips: false drops/comebacks 62/93 before the beat and bar rules, 4/8 after; with 4 bars cut
84 of 161 drops found, 1-bar fills 3 drops in 161.

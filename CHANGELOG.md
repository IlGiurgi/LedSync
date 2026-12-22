# Changelog

## 1.32 (46)
- New interface: a calm home with only the everyday controls, a side menu with pages (effects, colours, devices, audio, word clock, automatic, advanced), a mini player, and animated switches, sliders and choices.
- 9 new effects (45 in all): Words on the beat (word clocks), Northern lights, Bouncing balls, Psychedelic, Lightning, Confetti, Ocean waves, DNA helix and Tunnel. The new ones have real 2D versions on matrices and word clocks.
- 10 new colour palettes (19 in all): Neon, Cyberpunk, Vaporwave, Galaxy, Ice, Tropical, Pastel, Cherry blossom, Christmas and Italy.
- Drops: the build-up before a drop calms the lights down, the drop hits with a white flash and flashes on the next beats (switch "Drop", on by default). It only reacts to music with a steady beat, so ambient songs and short fills do not trigger it.
- Join several lights into one strip: effects like Meteor or Scroll travel from one light into the next instead of repeating on each.
- Bluetooth speakers: a button under "Light delay" measures the delay with a few beeps and the microphone and suggests the value.
- Beat colours: the chip pulses on every beat; effects with their own colours say so.
- New Windows version (Windows 10/11, 64-bit): the same effects, palettes and lights as the phone, with the same interface, from the PC's own audio. Installer or portable .exe in the release.

More details on the word clock and drops:
- New effect "Words on the beat": on every beat two to four words of the word clock light up in the gradient and fade over the beat, hi-hats make single letters sparkle, and every two bars the real time flashes in warm white (Italian 11x10 word clock layout; on other grids and strips it lights short runs of LEDs instead).
- "Words on the beat" on a drop: the whole clock lights up, every letter in a rainbow wave flowing across the face that pumps on each beat with a white ring from the centre, minute dots included; after about four seconds it fades back to the words and the real time flashes (needs the Drop switch on). It also fires on the smaller "comebacks" real songs have far more often: the bass back with a punch after a break of at least a second.
- New switch "Word clock: only the time, all lit on the drop" (Italian 11x10 word clocks): any effect shows only on the letters of the current time and its minute dots, like the clock's own "color only time" setting, and on a drop or a comeback of the bass the whole clock lights up for a few seconds. Turn the clock's own setting off to use it.
- Word clock, on the drop (new setting, also for "Words on the beat"): nothing, all lit (the rainbow show) or the effect everywhere for 5 s (the "only the time" mask opens, then closes again). With "only the time" the white drop flash stays on the time letters too.
- Drop detection: a short break without bass no longer counts as a long one (the bass level is floored, so it does not take seconds to climb back from silence), which gave late, false drops.

## 1.30 (31)
- Matrices and word clocks: 13 effects now have real 2D versions instead of rings from the centre: comets flying diagonally, fireworks rising and bursting, rain falling down the grid, rising flames, stars all over the grid, ripples from anywhere, water waves, lava lamp blobs, an 8-way kaleidoscope, a beating heart, a sweep that switches direction every bar, a VU meter that fills from the bottom and a scrolling spectrogram (Scroll). Spectrum (16 bands) becomes columns too.
- The extra LEDs after the grid (e.g. the minute dots) take the average colour of the picture.

## 1.29 (30)
- Uses less battery and Wi-Fi: frames that repeat the last one (e.g. dark during silence) are not sent again, only a refresh every 500 ms.
- New "Battery saver" switch: 25 updates per second instead of 50, effects keep their speed.
- The status line is built 5 times per second instead of 50.

## 1.28 (29)
- Cleaner top of the screen: no system title bar, the app logo next to the name.

## 1.27 (28)
- Effect previews follow the real music while the app is running and stay dark when it is stopped (no more demo song).

## 1.26 (27)
- Language switch (IT/EN button next to the title): automatic, Italian or English.

## 1.25 (26)
- Every effect tile shows a small animated preview, driven by a built-in demo song.
- Brightness per light (device options), on top of the overall brightness.

## 1.24 (25)
- Loading a favourite keeps the screen where it was instead of jumping back to the top.
- The guide explains how to delete a favourite (long-press).

## 1.23 (24)
- The "More effects" page stays open when you tap an effect, so you can try several in a row.

## 1.22 (23)
- The visualiser bars on the main screen take the colours of the effect that is playing (its gradient, or the chosen colour for Bass pulse).

## 1.21 (22)
- 8 new effects: Fireworks, Meteors, Beat ripples, Starry sky, Breathe, Heartbeat, Kaleidoscope, BPM Sweep (36 in total).

## 1.20 (21)
- Welcome pages on first launch that explain how to add and prepare lights (Yeelight/Govee LAN control, Hue button, WLED sync), start, customise, and what to avoid.
- New ⓘ button next to the title reopens the guide at any time.

## 1.19 (20)
- All pop-ups (device options, rename, add IP, favourites, diagnostics…) now use the app's own dark style instead of the phone's system dialogs.

## 1.18 (19)
- The visualiser bars on the main screen use the logo colours.

## 1.17 (18)
- English interface (Italian when the phone is set to Italian).
- Tempo detection: BPM shown while running, beat clock locked to the music.
- New effects: BPM Flash and BPM Chase, locked to the tempo.
- "Colours on the beat": the gradient steps forward on every beat.
- Automatic stop after 5, 15 or 30 minutes of silence.

## 1.16 (17)
- Fix: stopping and restarting quickly could leave the old run sending or stop the new one.
- Fix: a Yeelight still connecting when you pressed Stop could stay in music mode.
- A Wi-Fi drop on a Yeelight can no longer freeze the other lights (writes moved off the audio thread).
- Faster start: LED counts are read in parallel; an invalid address no longer blocks the start.
- Only the app's own Quick Settings tile can auto-start capture.
- Device info refresh no longer blocks WLED commands; fixed a thread leak when applying favourites.

## 1.15 (16)
- Govee lights (LAN API, found by "search network").
- Philips Hue lights through the bridge (press the link button once; ~10 changes per second shared by all lights).
- "Add IP" asks the device type first.

## 1.14 (15)
- Word clocks, ESPHome and other lights without WLED's JSON API now get the app's effects (and brightness) even in WLED Sound Sync mode.
- WLED commands (effects, speed, brightness) are only sent to real WLED devices: no more errors for Yeelight or the clock.

## 1.13 (14)
First public release as LedSync.
- 26 audio-reactive effects (many adapted from LedFx), gradients, mirror, blur, roll, favourites.
- Multiple WLED devices with per-device effect, direction, on/off, name, LED count and matrix layout.
- Yeelight support (music mode with automatic fallback, "test light"), ESPHome via the `wled` effect.
- Automatic effect change on the beat, microphone mode, notification action, Quick Settings tile.
- Connection and latency diagnostics.

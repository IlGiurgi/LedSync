# LedSync for Windows

The same engine as the Android app (audio analysis, beat tracking, every effect, WLED / Yeelight / Govee / Philips Hue),
with a Windows window and an icon next to the clock. It listens to whatever the PC is playing (WASAPI loopback of the
default output: Spotify, YouTube, games, films), or to the microphone.

## Layout

- `src/` Windows-only Java: window (`MainWindow`), tray and single instance (`DesktopMain`), sync loop (`Engine`, the
  desktop twin of `CaptureService`), audio input, network search, settings in `%APPDATA%\LedSync\settings.json`.
  The shared classes (`AudioAnalyzer`, `BeatTracker`, `DirectEffects`, `Tuning`, `ColorLight`, `YeelightLink`,
  `GoveeLink`, `HueLink`) are compiled straight from `app/src/main/java`, unchanged.
- `native/ledsync-audio.c` WASAPI capture: writes 16-bit mono 48 kHz PCM to stdout, follows the default device.
- `native/launcher.c` `LedSync.exe`: starts the bundled Java runtime inside its own process.
- `installer.nsi` per-user installer (no administrator rights).

## Build (on Linux)

    sudo apt install openjdk-21-jdk-headless mingw-w64 nsis zip unzip curl
    windows/build.sh

Output in `windows/build/`: `LedSync-<version>-windows-setup.exe` and `LedSync-<version>-windows-portable.zip`.

For development the window also runs on Linux with a made-up song instead of real audio:

    java -Dledsync.demo=true -jar windows/build/dist/LedSync/app/LedSync.jar

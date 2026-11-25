#!/usr/bin/env bash
# Builds LedSync for Windows on Linux: a portable folder/zip and an installer.
#   Needs: JDK 17+, mingw-w64 (x86_64-w64-mingw32-gcc, windres), nsis (makensis), python3, curl, unzip, zip.
#   Output: windows/build/LedSync-<version>-windows-portable.zip and LedSync-<version>-windows-setup.exe
# The Java runtime comes from the jdk4py wheel on PyPI (a jlinked Temurin JRE with java.desktop),
# the libraries from Maven Central; both are checked against the SHA-256 below.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/.." && pwd)"
OUT="$HERE/build"
CACHE="${CACHE:-$HERE/build/cache}"
VERSION=$(grep -oP "versionName '\K[^']+" "$ROOT/app/build.gradle")
MAJOR=${VERSION%%.*}; MINOR=${VERSION#*.}; MINOR=${MINOR%%.*}

RUNTIME_URL=https://files.pythonhosted.org/packages/ca/14/4baef08289d39b90bf31229b194b517c46e4b50dc5037ce54fa23db5fbb6/jdk4py-25.0.5.1-py3-none-win_amd64.whl
RUNTIME_SHA=faeb2e188e003a67c0b91a17a00f95ae0cf0e2f0803892d1e44c410eca0a08db
FLATLAF_URL=https://repo.maven.apache.org/maven2/com/formdev/flatlaf/3.8/flatlaf-3.8.jar
FLATLAF_SHA=8d8489dee6b9512a669be7670fd2d010f6a7dcfb23b622329ce3c61f8529e76b
JSON_URL=https://repo.maven.apache.org/maven2/org/json/json/20260814/json-20260814.jar
JSON_SHA=7dd2de1533e766e2b6c07d8194da85145ad313a167a4760050f5c9b6839604fe

fetch() {   # url sha256 file
    if [ ! -f "$3" ] || ! echo "$2  $3" | sha256sum -c --status; then
        curl -fsSL --retry 4 -o "$3" "$1"
        echo "$2  $3" | sha256sum -c --status || { echo "checksum mismatch: $1" >&2; exit 1; }
    fi
}

rm -rf "$OUT/dist" "$OUT/classes" "$OUT/obj"
mkdir -p "$CACHE" "$OUT/classes" "$OUT/obj" "$OUT/dist/LedSync/app"
DIST="$OUT/dist/LedSync"
fetch "$RUNTIME_URL" "$RUNTIME_SHA" "$CACHE/runtime.whl"
fetch "$FLATLAF_URL" "$FLATLAF_SHA" "$CACHE/flatlaf.jar"
fetch "$JSON_URL" "$JSON_SHA" "$CACHE/json.jar"

# ---- Java: the shared engine from the Android app + the Windows window
SHARED=(AudioAnalyzer BeatTracker DirectEffects Tuning ColorLight YeelightLink GoveeLink HueLink)
SRC=()
for f in "${SHARED[@]}"; do SRC+=("$ROOT/app/src/main/java/com/ledsync/phone/$f.java"); done
javac -nowarn --release 21 -encoding UTF-8 -cp "$CACHE/flatlaf.jar:$CACHE/json.jar" -d "$OUT/classes" \
      "${SRC[@]}" "$HERE"/src/com/ledsync/phone/*.java
cp -r "$HERE/res/." "$OUT/classes/"
printf 'Main-Class: com.ledsync.phone.DesktopMain\nImplementation-Version: %s\nClass-Path: flatlaf.jar json.jar\n' "$VERSION" > "$OUT/obj/manifest.txt"
jar cfm "$DIST/app/LedSync.jar" "$OUT/obj/manifest.txt" -C "$OUT/classes" .
cp "$CACHE/flatlaf.jar" "$CACHE/json.jar" "$DIST/app/"

# ---- native: launcher (runs Java inside LedSync.exe) and the WASAPI audio capture
CC=x86_64-w64-mingw32-gcc
RC=x86_64-w64-mingw32-windres
JNI_INC="$(dirname "$(dirname "$(readlink -f "$(command -v javac)")")")/include"
DEFS=(-DVER_MAJOR="$MAJOR" -DVER_MINOR="$MINOR" -DVER_STRING="\\\"$VERSION\\\"")
(cd "$HERE/native" && $RC "${DEFS[@]}" launcher.rc -O coff -o "$OUT/obj/launcher.res" \
                   && $RC "${DEFS[@]}" audio.rc -O coff -o "$OUT/obj/audio.res")
$CC -O2 -s -Wall -municode -mwindows -I"$HERE/native/include" -I"$JNI_INC" -o "$DIST/LedSync.exe" \
    "$HERE/native/launcher.c" "$OUT/obj/launcher.res" -lshell32
$CC -O2 -s -Wall -o "$DIST/ledsync-audio.exe" "$HERE/native/ledsync-audio.c" "$OUT/obj/audio.res" \
    -lole32 -lwinmm -luuid -static

# ---- Java runtime
rm -rf "$OUT/obj/wheel" && mkdir -p "$OUT/obj/wheel"
unzip -q "$CACHE/runtime.whl" 'jdk4py/java-runtime/*' -d "$OUT/obj/wheel"
mv "$OUT/obj/wheel/jdk4py/java-runtime" "$DIST/runtime"

cp "$ROOT/LICENSE" "$DIST/LICENSE.txt"
cp "$HERE/NOTICE-windows.txt" "$DIST/NOTICE.txt"

# ---- packages
rm -f "$OUT"/LedSync-*-windows-*
(cd "$OUT/dist" && zip -qr9 "$OUT/LedSync-$VERSION-windows-portable.zip" LedSync)
(cd "$HERE" && makensis -V2 -DVERSION="$VERSION" -DDIST="$DIST" -DOUT="$OUT/LedSync-$VERSION-windows-setup.exe" installer.nsi)
ls -la "$OUT"/LedSync-*-windows-*

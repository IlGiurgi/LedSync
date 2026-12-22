#!/bin/sh
# Builds LedSync for Windows (Rust) on Linux: LedSync.exe, a portable zip and a per-user setup.exe.
#   Needs: Rust with the x86_64-pc-windows-gnu target, mingw-w64 (windres + linker), nsis (makensis), zip.
set -e
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(dirname "$HERE")"
OUT="${OUT:-$HERE/build}"
VERSION="$(sed -n 's/^version *= *"\([0-9]*\.[0-9]*\).*/\1/p' "$HERE/Cargo.toml" | head -1)"
cd "$HERE"
cargo build --release --target x86_64-pc-windows-gnu
DIST="$OUT/dist/LedSync"
rm -rf "$OUT/dist" && mkdir -p "$DIST"
cp target/x86_64-pc-windows-gnu/release/ledsync.exe "$DIST/LedSync.exe"
cp "$ROOT/LICENSE" "$DIST/LICENSE.txt"
cp "$HERE/NOTICE-windows.txt" "$DIST/NOTICE.txt"
rm -f "$OUT"/LedSync-*-windows-*
(cd "$OUT/dist" && zip -qr9 "$OUT/LedSync-$VERSION-windows-portable.zip" LedSync)
makensis -V2 -DVERSION="$VERSION" -DDIST="$DIST" -DOUT="$OUT/LedSync-$VERSION-windows-setup.exe" installer.nsi
ls -la "$OUT"/LedSync-*-windows-*

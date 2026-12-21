#!/usr/bin/env bash
# Builds a release binary with the server URL compiled in and wraps it in target/macos/Pomodoru.app.
set -euo pipefail
umask 022
: "${POMODORU_API_URL:?set POMODORU_API_URL to the server the app should use, e.g. https://pomodoru.<subdomain>.workers.dev}"
export POMODORU_API_URL

desktop="$(cd "$(dirname "$0")/.." && pwd)"
cd "$desktop"
cargo build --release
target="${CARGO_TARGET_DIR:-$desktop/target}"

version="$(cargo metadata --no-deps --format-version 1 | python3 -I -c 'import json,sys; print(json.load(sys.stdin)["packages"][0]["version"])')"
app="$target/macos/Pomodoru.app"
rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
install -m755 "$target/release/pomodoru" "$app/Contents/MacOS/pomodoru"
strip "$app/Contents/MacOS/pomodoru"

iconset="$(mktemp -d)/Pomodoru.iconset"
trap 'rm -rf "$(dirname "$iconset")"' EXIT
mkdir -p "$iconset"
for size in 16 32 128 256 512; do
  sips -z "$size" "$size" ../mobile/assets/images/icon.png --out "$iconset/icon_${size}x${size}.png" >/dev/null
  sips -z $((size * 2)) $((size * 2)) ../mobile/assets/images/icon.png --out "$iconset/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$iconset" -o "$app/Contents/Resources/Pomodoru.icns"
cp assets/fonts/OFL-Inter.txt assets/fonts/OFL-Fraunces.txt "$app/Contents/Resources/"

cat >"$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>Pomodoru</string>
  <key>CFBundleDisplayName</key><string>Pomodoru</string>
  <key>CFBundleIdentifier</key><string>app.pomodoru.desktop</string>
  <key>CFBundleExecutable</key><string>pomodoru</string>
  <key>CFBundleIconFile</key><string>Pomodoru</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$version</string>
  <key>CFBundleVersion</key><string>$version</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST

# Ad-hoc signature: Apple Silicon refuses unsigned binaries, and this needs no developer account.
codesign --force --deep --sign - "$app"
echo "$app"

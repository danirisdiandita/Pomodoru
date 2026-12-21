#!/usr/bin/env bash
# Builds a release binary with the server URL compiled in and wraps it in target/debian/pomodoru_<version>_<arch>.deb.
set -euo pipefail
umask 022
: "${POMODORU_API_URL:?set POMODORU_API_URL to the server the package should use, e.g. https://pomodoru.<subdomain>.workers.dev}"
export POMODORU_API_URL

desktop="$(cd "$(dirname "$0")/.." && pwd)"
cd "$desktop"
cargo build --release
target="${CARGO_TARGET_DIR:-$desktop/target}"

version="$(cargo metadata --no-deps --format-version 1 | python3 -I -c 'import json,sys; print(json.load(sys.stdin)["packages"][0]["version"])')"
arch="$(dpkg --print-architecture)"
out="$target/debian"
root="$(mktemp -d)"
chmod 755 "$root"
trap 'rm -rf "$root"' EXIT

install -s -Dm755 "$target/release/pomodoru" "$root/usr/bin/pomodoru"
install -Dm644 packaging/pomodoru.desktop "$root/usr/share/applications/pomodoru.desktop"
for size in 64 128 256 512; do
  dir="$root/usr/share/icons/hicolor/${size}x${size}/apps"
  mkdir -p "$dir"
  convert ../mobile/assets/images/icon.png -resize "${size}x${size}" "$dir/pomodoru.png"
done
install -Dm644 assets/fonts/OFL-Inter.txt "$root/usr/share/doc/pomodoru/OFL-Inter.txt"
install -Dm644 assets/fonts/OFL-Fraunces.txt "$root/usr/share/doc/pomodoru/OFL-Fraunces.txt"

# dpkg-shlibdeps needs a debian/control next to the files it inspects.
mkdir -p "$root/debian"
printf 'Source: pomodoru\n\nPackage: pomodoru\nArchitecture: any\n' >"$root/debian/control"
depends="$(cd "$root" && dpkg-shlibdeps -O usr/bin/pomodoru 2>/dev/null | sed -n 's/^shlibs:Depends=//p')"
rm -rf "$root/debian"

mkdir -p "$root/DEBIAN"
cat >"$root/DEBIAN/control" <<CONTROL
Package: pomodoru
Version: $version
Architecture: $arch
Maintainer: Pomodoru <noreply@pomodoru.invalid>
Installed-Size: $(du -sk --exclude=DEBIAN "$root" | cut -f1)
Depends: $depends, xdg-utils
Section: utils
Priority: optional
Description: Pomodoro timer with a yearly focus heatmap
 Desktop client for Pomodoru. Server: $POMODORU_API_URL
CONTROL

mkdir -p "$out"
deb="$out/pomodoru_${version}_${arch}.deb"
dpkg-deb --root-owner-group --build "$root" "$deb" >/dev/null
echo "$deb"

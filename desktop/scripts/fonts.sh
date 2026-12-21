#!/usr/bin/env bash
# Regenerates assets/fonts/ as static instances of the Google Fonts variable TTFs (OFL).
# Static files because gpui matches fonts by family + weight, not by variation axes.
set -euo pipefail
out="$(cd "$(dirname "$0")/.." && pwd)/assets/fonts"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
base=https://github.com/google/fonts/raw/main/ofl
curl -sSLf -o "$tmp/Inter.ttf" "$base/inter/Inter%5Bopsz,wght%5D.ttf"
curl -sSLf -o "$tmp/Fraunces.ttf" "$base/fraunces/Fraunces%5BSOFT,WONK,opsz,wght%5D.ttf"
curl -sSLf -o "$out/OFL-Inter.txt" "$base/inter/OFL.txt"
curl -sSLf -o "$out/OFL-Fraunces.txt" "$base/fraunces/OFL.txt"
for w in 400:Regular 500:Medium 600:SemiBold 700:Bold; do
  python3 -I -m fontTools.varLib.instancer "$tmp/Inter.ttf" "wght=${w%%:*}" opsz=14 \
    --update-name-table -o "$out/Inter-${w##*:}.ttf"
done
for w in 400:Regular 600:SemiBold; do
  python3 -I -m fontTools.varLib.instancer "$tmp/Fraunces.ttf" "wght=${w%%:*}" opsz=72 SOFT=50 WONK=0 \
    --update-name-table -o "$out/Fraunces-${w##*:}.ttf"
done

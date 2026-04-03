#!/usr/bin/env bash
# gen_icons.sh — Generate all required icon sizes from assets/icons/icon.svg
#
# Requirements:
#   Linux: sudo apt install imagemagick icoutils
#
# Usage:
#   chmod +x gen_icons.sh
#   ./gen_icons.sh

set -euo pipefail

SRC="assets/icons/icon.svg"
OUT="assets/icons"

# -------------------------------------------- Dependency Check --------------------------------------------

check_deps() {
  local missing=()
  
  if ! command -v convert &>/dev/null; then
    missing+=("imagemagick")
  fi
  
  if ! command -v icotool &>/dev/null; then
    missing+=("icoutils")
  fi
  
  if [[ ${#missing[@]} -gt 0 ]]; then
    echo "❌ Missing dependencies: ${missing[*]}"
    echo ""
    if [[ "$OSTYPE" == "darwin"* ]]; then
      echo "Install with: brew install imagemagick libicns"
    elif [[ "$OSTYPE" == "linux-gnu"* ]]; then
      echo "Install with: sudo apt install imagemagick icoutils libicns-utils"
    fi
    exit 1
  fi
}

# -------------------------------------------- Main --------------------------------------------

check_deps

if [ ! -f "$SRC" ]; then
  echo "❌ Source icon not found at $SRC"
  exit 1
fi

mkdir -p "$OUT"

echo "→ Generating PNG sizes from $SRC..."

for SIZE in 16 32 64 128 256 512; do
  convert -background none -density 300 -resize "${SIZE}x${SIZE}" "$SRC" "$OUT/${SIZE}x${SIZE}.png"
  echo "  ✔ ${SIZE}x${SIZE}.png"
done

# Retina
convert -background none -density 300 -resize "256x256" "$SRC" "$OUT/128x128@2x.png"
echo "  ✔ 128x128@2x.png"

echo "→ Building icon.ico (Windows)..."
icotool -c -o "$OUT/icon.ico" \
  "$OUT/16x16.png" \
  "$OUT/32x32.png" \
  "$OUT/64x64.png" \
  "$OUT/128x128.png" \
  "$OUT/256x256.png"
echo "  ✔ icon.ico"

echo "→ Building icon.icns (macOS)..."
ICONSET="$OUT/treegotchi.iconset"
mkdir -p "$ICONSET"

cp "$OUT/16x16.png"       "$ICONSET/icon_16x16.png"
cp "$OUT/32x32.png"       "$ICONSET/icon_16x16@2x.png"
cp "$OUT/32x32.png"       "$ICONSET/icon_32x32.png"
cp "$OUT/64x64.png"       "$ICONSET/icon_32x32@2x.png"
cp "$OUT/128x128.png"     "$ICONSET/icon_128x128.png"
cp "$OUT/128x128@2x.png"  "$ICONSET/icon_128x128@2x.png"
cp "$OUT/256x256.png"     "$ICONSET/icon_256x256.png"
cp "$OUT/512x512.png"     "$ICONSET/icon_256x256@2x.png"
cp "$OUT/512x512.png"     "$ICONSET/icon_512x512.png"

if command -v iconutil &>/dev/null; then
  iconutil -c icns "$ICONSET" -o "$OUT/icon.icns"
  echo "  ✔ icon.icns (via iconutil)"
elif command -v png2icns &>/dev/null; then
  png2icns "$OUT/icon.icns" \
    "$ICONSET/icon_16x16.png" \
    "$ICONSET/icon_32x32.png" \
    "$ICONSET/icon_128x128.png" \
    "$ICONSET/icon_256x256.png" \
    "$ICONSET/icon_512x512.png"
  echo "  ✔ icon.icns (via png2icns)"
else
  echo "  ⚠ Skipping .icns — run on macOS or install libicns-utils"
fi

rm -rf "$ICONSET"

echo ""
echo "✨ All icons generated in $OUT/"
ls -lh "$OUT/" | grep -E '\.(png|ico|icns)$'

#!/usr/bin/env bash
# Regenerate the English screenshots used by README.md.
set -euo pipefail
cd "$(dirname "$0")/.."

OUT="docs/screenshots"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
mkdir -p "$OUT"

scenes=(demo-en source-en table-en board-en search-en palette-en settings-en graph-en link-dialog-en image-dialog-en)
names=(preview source table-editor board search command-palette settings graph link-dialog image-dialog)

for i in "${!scenes[@]}"; do
  scene="${scenes[$i]}"
  echo "Capturing $scene…"
  cargo run --quiet -- --snap "$TMP/$scene.png" --scene "$scene" --settle
done

resize=""
if command -v magick >/dev/null 2>&1; then
  resize="magick"
elif command -v convert >/dev/null 2>&1; then
  resize="convert"
fi

for i in "${!scenes[@]}"; do
  scene="${scenes[$i]}"
  name="${names[$i]}"
  if [ -n "$resize" ]; then
    "$resize" "$TMP/$scene.png" -resize 1600x "$OUT/$name.png"
  else
    # Without ImageMagick the 2x captures still work; they are just larger.
    cp "$TMP/$scene.png" "$OUT/$name.png"
  fi
  echo "Wrote $OUT/$name.png"
done

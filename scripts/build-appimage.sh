#!/usr/bin/env bash
# Build a Linux x86_64 AppImage in dist/.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

NAME="Kyanote Dev"
APP_ID="dev.kyanote.app.dev"
OUT="dist/Kyanote-Dev-x86_64.AppImage"
APP="target/appimage"
APPDIR="$APP/AppDir"

cargo build --release
rm -rf "$APP"
mkdir -p \
  "$APPDIR/usr/bin" \
  "$APPDIR/usr/share/applications" \
  "$APPDIR/usr/share/icons/hicolor/256x256/apps" \
  "$APPDIR/usr/share/icons/hicolor/512x512/apps" \
  "$APPDIR/usr/share/icons/hicolor/1024x1024/apps"

install -m755 target/release/note-app "$APPDIR/usr/bin/kyanote-dev"
install -m644 packaging/linux/dev.kyanote.app.dev.desktop "$APPDIR/usr/share/applications/"
install -m644 packaging/linux/dev.kyanote.app.dev.desktop "$APPDIR/"
install -m644 assets/kyanote-dev-icon.png "$APPDIR/usr/share/icons/hicolor/1024x1024/apps/kyanote-dev.png"

MAGICK="$(command -v magick || command -v convert || true)"
if [ -n "$MAGICK" ]; then
  "$MAGICK" assets/kyanote-dev-icon.png -resize 256x256 "$APPDIR/usr/share/icons/hicolor/256x256/apps/kyanote-dev.png"
  "$MAGICK" assets/kyanote-dev-icon.png -resize 512x512 "$APPDIR/usr/share/icons/hicolor/512x512/apps/kyanote-dev.png"
else
  cp assets/kyanote-dev-icon.png "$APPDIR/usr/share/icons/hicolor/256x256/apps/kyanote-dev.png"
  cp assets/kyanote-dev-icon.png "$APPDIR/usr/share/icons/hicolor/512x512/apps/kyanote-dev.png"
fi
cp "$APPDIR/usr/share/icons/hicolor/256x256/apps/kyanote-dev.png" "$APPDIR/kyanote-dev.png"

cat > "$APPDIR/AppRun" <<'APPRUN'
#!/bin/sh
HERE="$(dirname "$(readlink -f "$0")")"
exec "$HERE/usr/bin/kyanote-dev" "$@"
APPRUN
chmod +x "$APPDIR/AppRun"

TOOL="${APPIMAGETOOL:-target/tools/appimagetool}"
if [ ! -x "$TOOL" ]; then
  mkdir -p "$(dirname "$TOOL")"
  echo "Downloading appimagetool…"
  curl -L --fail --silent --show-error \
    -o "$TOOL" \
    https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-x86_64.AppImage
  chmod +x "$TOOL"
fi

mkdir -p dist
ARCH=x86_64 "$TOOL" --no-appstream "$APPDIR" "$OUT"
echo "Built $OUT"

#!/usr/bin/env bash
# Install Kyanote for the current user on Linux.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
PREFIX="${PREFIX:-$HOME/.local}"
BIN_DIR="$PREFIX/bin"
APP_DIR="$PREFIX/share/applications"
ICON_DIR="$PREFIX/share/icons/hicolor/1024x1024/apps"

cd "$ROOT"
cargo build --release

install -Dm755 target/release/note-app "$BIN_DIR/kyanote"
install -Dm644 assets/kyanote-crystal-icon.png "$ICON_DIR/kyanote.png"
install -Dm644 packaging/linux/com.kyanote.app.desktop "$APP_DIR/com.kyanote.app.desktop"
rm -f "$APP_DIR/dev.kyanote.app.desktop"

if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database "$APP_DIR" >/dev/null 2>&1 || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
  gtk-update-icon-cache -q "$PREFIX/share/icons/hicolor" 2>/dev/null || true
fi

echo "Kyanote instalado en $BIN_DIR/kyanote"
echo "Abrilo desde el menú de aplicaciones o ejecutá: kyanote"

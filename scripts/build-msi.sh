#!/usr/bin/env bash
# Build a Windows x64 MSI in dist/ with msitools' wixl (no Windows needed).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
OUT="dist/Kyanote-Dev-${VERSION}-x64.msi"
# MSI only accepts numeric product versions; strip -dev.1/-beta.1 for the package metadata.
MSI_VERSION="${VERSION%%-*}"

WIXL="${WIXL:-}"
if [ -z "$WIXL" ]; then
  if command -v wixl >/dev/null 2>&1; then
    WIXL="$(command -v wixl)"
  elif [ -x "$ROOT/target/tools/msitools/usr/bin/wixl" ]; then
    WIXL="$ROOT/target/tools/msitools/usr/bin/wixl"
    export LD_LIBRARY_PATH="$ROOT/target/tools/msitools/usr/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
  else
    echo "wixl no está instalado. Instalá msitools (pacman -S msitools, apt install msitools) o seteá WIXL=/ruta/a/wixl." >&2
    exit 1
  fi
fi

if [ ! -f dist/Kyanote-Dev.exe ]; then
  ./scripts/build-windows.sh
fi

mkdir -p dist
# wixl extracts <Icon SourceFile> into ./Icon; keep the tree clean even when it fails.
cleanup() { rm -rf "$ROOT/Icon"; }
trap cleanup EXIT
"$WIXL" -a x64 -D "Version=$MSI_VERSION" -o "$OUT" packaging/windows/kyanote.wxs
cleanup
echo "Built $OUT"

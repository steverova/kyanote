#!/usr/bin/env bash
# Build the Linux AppImage and, when a cross toolchain is available, the Windows .exe.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

./scripts/build-appimage.sh
if command -v cargo-xwin >/dev/null 2>&1 || command -v cargo >/dev/null 2>&1; then
  ./scripts/build-windows.sh || echo "Windows cross-build failed; see the error above."
  ./scripts/build-msi.sh || echo "MSI build skipped; install msitools or set WIXL."
fi

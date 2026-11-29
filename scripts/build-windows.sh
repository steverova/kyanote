#!/usr/bin/env bash
# Cross-build a Windows x86_64 .exe in dist/ using cargo-xwin (MSVC headers/libs, no Windows).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

if ! command -v cargo-xwin >/dev/null 2>&1; then
  echo "Installing cargo-xwin…"
  cargo install cargo-xwin --locked
fi
rustup target add x86_64-pc-windows-msvc

cargo xwin build --release --target x86_64-pc-windows-msvc
mkdir -p dist
cp target/x86_64-pc-windows-msvc/release/note-app.exe dist/Kyanote-Dev.exe
echo "Built dist/Kyanote-Dev.exe"

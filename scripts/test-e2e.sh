#!/usr/bin/env bash
# End-to-end: real vault worker, temp vault on disk and headless pointer/keyboard input.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo test e2e:: -- --test-threads=1 "$@"

#!/usr/bin/env bash
# Pemeriksaan wajib: format, clippy, unit test.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
export PATH="$HOME/.cargo/bin:$PATH"

python3 scripts/decode_aset.py

cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets

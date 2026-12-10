#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

echo "Building lg-wasm (wasm32-unknown-unknown --release)..."
cargo build -p lg-wasm --target wasm32-unknown-unknown --release --locked

SRC="target/wasm32-unknown-unknown/release/lg_wasm.wasm"
DST="typst-pkg/assets/liquid-glass.wasm"
mkdir -p "$(dirname "$DST")"
cp "$SRC" "$DST"

if command -v wasm-opt >/dev/null 2>&1; then
  echo "Optimizing with wasm-opt -O3..."
  wasm-opt -O3 \
    --enable-bulk-memory \
    --enable-nontrapping-float-to-int \
    --enable-sign-ext \
    --enable-mutable-globals \
    --enable-reference-types \
    --enable-multivalue \
    "$DST" -o "$DST"
fi

ls -lh "$DST"

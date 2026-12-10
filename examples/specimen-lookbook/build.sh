#!/usr/bin/env bash
set -euo pipefail

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PPI="${LG_PPI:-162}"
BG_DIR="$DIR/.lg-bg-specimen"

rm -rf "$BG_DIR"
mkdir -p "$BG_DIR"

echo "Pass 1: Rasterizing 6 lookbook plates at ${PPI} PPI (2160x1215)..."
typst compile --root "$DIR" --input lg-pass=bg --ppi "$PPI" \
  "$DIR/liquid-glass-specimen.typ" "$BG_DIR/page-{p}.png"

echo "Pass 2: Compiling final 2-Pass Liquid Glass PDF lookbook..."
typst compile --root "$DIR" --input lg-bg=".lg-bg-specimen/page-{p}.png" --input lg-ppi="$PPI" \
  "$DIR/liquid-glass-specimen.typ" "$DIR/liquid-glass-specimen.pdf"

rm -rf "$BG_DIR"
ls -lh "$DIR/liquid-glass-specimen.pdf"
pdfinfo "$DIR/liquid-glass-specimen.pdf" | grep -E "Pages|Page size"

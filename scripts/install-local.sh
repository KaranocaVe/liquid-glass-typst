#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
PKG_SRC="$ROOT_DIR/typst-pkg"
PKG_NAME="liquidglass"
PKG_VER="0.1.0" # x-release-please-version

if [[ "$(uname -s)" == "Darwin" ]]; then
  DATA_DIR="${XDG_DATA_HOME:-$HOME/Library/Application Support}"
else
  DATA_DIR="${XDG_DATA_HOME:-$HOME/.local/share}"
fi

TARGET_DIR="$DATA_DIR/typst/packages/local/$PKG_NAME/$PKG_VER"
mkdir -p "$(dirname "$TARGET_DIR")"
rm -rf "$TARGET_DIR"
ln -s "$PKG_SRC" "$TARGET_DIR"
echo "Installed @local/$PKG_NAME:$PKG_VER -> $TARGET_DIR"

#!/usr/bin/env bash
# Builds the smooth-cursor hot dylib (and its state-ABI sidecar) with the local
# Blood toolchain. Usage: build.sh [output-dir]   (default: ./dist)
# The image base name is the plugin id the window's config gate answers to:
# drop smooth-cursor.dylib (+ smooth-cursor.dylib.state-abi.json) into
# $PORT_HOT_PLUGINS_DIR or ~/.local/share/port/hot-plugins/.
# The image is staged inside the output directory and renamed into place
# only when complete: a window watching that directory must never dlopen a
# partially written .so (see G7 in ../MIGRATION.md).
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
out="${1:-$here/dist}"
case "$out" in
    /*) ;;
    *) out="$(pwd)/$out" ;;
esac
mkdir -p "$out"
stage="$out/.stage.$$"
mkdir -p "$stage"
trap 'rm -rf "$stage"' EXIT
export PATH="$HOME/.local/blood:$PATH"
export BLOOD_CC="$(command -v clang)"
cd "$here"
blood build port.smooth_cursor.main.plugin_hook --emit dylib --state-type port.smooth_cursor.SmoothState -o "$stage/smooth-cursor.dylib"
mv "$stage/smooth-cursor.dylib" "$out/smooth-cursor.dylib"
mv "$stage/smooth-cursor.dylib.state-abi.json" "$out/smooth-cursor.dylib.state-abi.json"
rmdir "$stage"
trap - EXIT
echo "built: $out/smooth-cursor.dylib (+ .state-abi.json sidecar)"
cat "$out/smooth-cursor.dylib.state-abi.json"

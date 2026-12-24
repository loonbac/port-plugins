#!/usr/bin/env bash
# Builds the shortcuts hot dylib (and its state-ABI sidecar) with the local
# Blood toolchain. Usage: build.sh [output-dir]   (default: ./dist)
# The image base name is the plugin id the window's config gate answers to:
# drop shortcuts.dylib (+ shortcuts.dylib.state-abi.json) into
# $PORT_HOT_PLUGINS_DIR or ~/.local/share/port/hot-plugins/.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
out="${1:-$here/dist}"
mkdir -p "$out"
export PATH="$HOME/.local/blood:$PATH"
export BLOOD_CC="$(command -v clang)"
cd "$here"
blood build port.shortcuts_hot.main.plugin_hook --emit dylib --state-type port.shortcuts_hot.ShortcutsState -o "$out/shortcuts.dylib"
echo "built: $out/shortcuts.dylib (+ .state-abi.json sidecar)"
cat "$out/shortcuts.dylib.state-abi.json"

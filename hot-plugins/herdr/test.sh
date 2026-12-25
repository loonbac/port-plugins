#!/usr/bin/env bash
# Deterministic check of the herdr hot dylib against a host built from
# the port demo sources (loader + --export-rt), without touching the port
# repo: copies blood/hot-plugins to a temp dir, swaps in tests/host_main.blood,
# builds host + plugin, and asserts the exact hook answers plus dynamic
# [appearance] padding updates in an isolated PORT_CONFIG file.
# PORT_REPO overrides the port checkout (default ~/Proyectos/port).
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
port_repo="${PORT_REPO:-$HOME/Proyectos/port}"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
cp -r "$port_repo/blood/hot-plugins" "$work/hostsrc"
cp "$here/tests/host_main.blood" "$work/hostsrc/src/host.blood"
# Layout drift guard: vendored paint.blood body must match the host source.
if ! diff <(tail -n +6 "$here/src/paint.blood") "$work/hostsrc/src/paint.blood" >/dev/null; then
    echo "paint.blood vendored diverges from the host copy; re-vendor and rebuild" >&2
    exit 1
fi
printf '%s' '# keep-user-comment
[transparency]
enabled = true
opacity = 0.85

[appearance] # user note
enabled = true
padding_left = 246
padding_top = 50
padding_right = 12' > "$work/test-config.toml"
export PORT_CONFIG="$work/test-config.toml"
export PATH="$HOME/.local/blood:$PATH"
export BLOOD_CC="$(command -v clang)"
"$here/build.sh" "$work/plug" >/dev/null
cd "$work/hostsrc"
blood build port.hot_plugins.host.main --export-rt --state-type port.hot_plugins.PluginState -o "$work/host" >/dev/null
"$work/host" "$work/plug/herdr.dylib" "$work/test-config.toml"

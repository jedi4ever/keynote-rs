#!/usr/bin/env bash
# The desktop app's frontend (ADR 0018, docs/desktop.md): copies the built web player
# (web/dist, scripts/build-web.sh) into desktop/dist byte for byte and adds the app's own
# host page (desktop/frontend: desktop.html frames index.html and hands it decks through
# the player's postMessage API) and the licences of the app's own crates. The Tauri build
# embeds desktop/dist. Nothing of the player is edited: its meta CSP stays and Tauri's
# header policy (tauri.conf.json) applies on top. Runs on Linux, macOS and Git Bash.
set -euo pipefail
cd "$(dirname "$0")/.."

src=web/dist
out=desktop/dist
python=${PYTHON:-python3}

if [ ! -f "$src/index.html" ] || [ ! -f "$src/pkg/keynote_wasm_bg.wasm" ]; then
    echo "$src is missing or incomplete: run scripts/build-web.sh first (docs/web-player.md)" >&2
    exit 1
fi

rm -rf "$out"
cp -R "$src" "$out"
for file in desktop/frontend/*; do
    if [ -e "$out/$(basename "$file")" ]; then
        echo "$file would replace a player file in $src" >&2
        exit 1
    fi
    cp "$file" "$out/"
done
if ! diff -r -q -x 'desktop.*' -x THIRD-PARTY-LICENSES-desktop.md "$src" "$out"; then
    echo "$out differs from $src" >&2
    exit 1
fi
if [ "${KEYNOTE_DESKTOP_LICENSES:-1}" = 1 ]; then
    (cd desktop && "$python" ../scripts/rust_third_party_licenses.py \
        dist/THIRD-PARTY-LICENSES-desktop.md keynote-desktop)
fi
echo "desktop/dist: $(find "$out" -type f | wc -l | tr -d ' ') files ($src unchanged + desktop/frontend)"

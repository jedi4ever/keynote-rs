#!/usr/bin/env bash
# Launch test of the Linux desktop app (docs/desktop.md): starts the packaged app under Xvfb
# the way a file manager does (`keynote-viewer DECK`), waits until the player reports the
# deck it showed, takes a screenshot of the screen and checks the slide count. Runs inside
# the build root (scripts/desktop-docker.sh launch) after `bundle`; needs the public corpus
# (`make corpus`). Screenshots go to OUT (default /out).
#
#   scripts/desktop-launch-test.sh [OUT]
#
# Cases: the binary from the .deb with a zipped deck (Keynote 9), the same binary with a
# package folder (Keynote 2, zipped in memory by the app), the AppImage with a zipped deck,
# and a start without a deck (the player only has to say it is ready).
set -euo pipefail
cd "$(dirname "$0")/.."

out=${1:-/out}
decks=corpus/libetonyek-test/testset/Keynote
bundle=desktop/target/release/bundle
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$out"

dpkg -x "$(ls "$bundle"/deb/*.deb)" "$work/deb"
deb_bin=$work/deb/usr/bin/keynote-viewer
appimage=$(ls "$bundle"/appimage/*.AppImage)

display=77
# launch NAME EXPECTED_SLIDES PROGRAM [DECK]: one run on a fresh Xvfb screen.
launch() {
    local name=$1 slides=$2 program=$3 log=$work/$1.log status=0
    shift 3
    display=$((display + 1))
    Xvfb ":$display" -screen 0 1280x800x24 -nolisten tcp >/dev/null 2>&1 &
    local xvfb=$!
    sleep 1
    DISPLAY=":$display" KEYNOTE_VIEWER_SMOKE=1 KEYNOTE_VIEWER_SMOKE_LINGER_MS=5000 \
        dbus-run-session -- "$program" "$@" >"$log" 2>&1 &
    local app=$!
    for _ in $(seq 1 120); do
        grep -qE 'page (opened|ready|error):' "$log" 2>/dev/null && break
        kill -0 "$app" 2>/dev/null || break
        sleep 1
    done
    sleep 3 # the slides' pictures and layout settle
    import -display ":$display" -window root "$out/launch-$name.png" 2>/dev/null || true
    wait "$app" || status=$?
    kill "$xvfb" 2>/dev/null || true
    wait "$xvfb" 2>/dev/null || true
    echo "== $name (exit $status)"
    grep 'keynote-viewer:' "$log" | sed 's/^/   /'
    if [ "$status" -ne 0 ]; then
        echo "launch $name: exit $status" >&2
        sed 's/^/   | /' "$log" >&2
        return 1
    fi
    if [ "$slides" = ready ]; then
        grep -q 'page ready:' "$log"
    else
        grep -q "page opened: slides=$slides\$" "$log" || {
            echo "launch $name: expected slides=$slides" >&2
            return 1
        }
    fi
    echo "   passed: $out/launch-$name.png"
}

launch zip 6 "$deb_bin" "$decks/9/images.key"
launch folder 6 "$deb_bin" "$decks/2/images.key"
launch appimage 6 "$appimage" "$decks/9/images.key"
launch empty ready "$deb_bin"
echo "launch tests passed"

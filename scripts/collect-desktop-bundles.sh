#!/usr/bin/env bash
# Copies the desktop installers Tauri wrote for this OS into OUT with release names
# (keynote-viewer-<tag>-<os>.<ext>), for .github/workflows/release.yml (ADR 0018).
#
#   scripts/collect-desktop-bundles.sh TAG OUT
set -euo pipefail
cd "$(dirname "$0")/.."

tag=${1//\//-}
out=$2
mkdir -p "$out"
name="keynote-viewer-$tag"

one() { # one PATTERN: the single file matching it, or fail (no arrays: macOS bash 3.2)
    local count=0 found=
    for f in $1; do
        if [ -e "$f" ]; then
            count=$((count + 1))
            found=$f
        fi
    done
    if [ "$count" -ne 1 ]; then
        echo "expected one file for $1, found $count" >&2
        exit 1
    fi
    printf '%s\n' "$found"
}

case "$(uname -s)" in
    Darwin)
        bundle=desktop/target/universal-apple-darwin/release/bundle
        cp "$(one "$bundle/dmg/*.dmg")" "$out/$name-macos-universal.dmg"
        app=$(one "$bundle/macos/*.app")
        tar -C "$(dirname "$app")" -czf "$out/$name-macos-universal.app.tar.gz" "$(basename "$app")"
        ;;
    Linux)
        bundle=desktop/target/release/bundle
        cp "$(one "$bundle/deb/*.deb")" "$out/$name-linux-amd64.deb"
        cp "$(one "$bundle/appimage/*.AppImage")" "$out/$name-linux-x86_64.AppImage"
        ;;
    MINGW* | MSYS* | CYGWIN*)
        bundle=desktop/target/release/bundle
        cp "$(one "$bundle/msi/*.msi")" "$out/$name-windows-x64.msi"
        cp "$(one "$bundle/nsis/*-setup.exe")" "$out/$name-windows-x64-setup.exe"
        ;;
    *)
        echo "unknown OS $(uname -s)" >&2
        exit 1
        ;;
esac
ls -l "$out"

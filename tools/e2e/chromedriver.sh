#!/usr/bin/env bash
# Fetch the chromedriver that matches the installed Chrome into ~/.cache/kn-e2e/ (ADR 0019)
# and print its path. Idempotent: a cached driver whose checksum and version still match is
# reused without network access.
#
# Chrome for Testing lists a chromedriver for every Chrome build; this picks the exact build
# of the installed Chrome when listed, else the newest build of the same major version. The
# download is checked against the MD5 that Google's storage reports for it (x-goog-hash), and
# the unpacked driver must report the same major version as Chrome.
#
# Environment: KN_CHROME (the Chrome binary; default: google-chrome, chromium, or the macOS
# app), XDG_CACHE_HOME (default ~/.cache). Needs curl, jq, unzip and openssl or base64+md5sum.
set -euo pipefail

json_url=https://googlechromelabs.github.io/chrome-for-testing/known-good-versions-with-downloads.json
cache="${XDG_CACHE_HOME:-$HOME/.cache}/kn-e2e"

die() {
    echo "chromedriver.sh: $*" >&2
    exit 1
}

find_chrome() {
    if [ -n "${KN_CHROME:-}" ]; then
        echo "$KN_CHROME"
        return
    fi
    for name in google-chrome google-chrome-stable chromium chromium-browser; do
        if command -v "$name" >/dev/null 2>&1; then
            command -v "$name"
            return
        fi
    done
    mac="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
    [ -x "$mac" ] && echo "$mac" && return
    die "no Chrome found (set KN_CHROME)"
}

platform() {
    case "$(uname -s)-$(uname -m)" in
        Linux-x86_64) echo linux64 ;;
        Darwin-arm64) echo mac-arm64 ;;
        Darwin-x86_64) echo mac-x64 ;;
        *) die "no chromedriver build for $(uname -s) $(uname -m)" ;;
    esac
}

# The base64 MD5 of a file, as x-goog-hash reports it.
md5_base64() {
    if command -v openssl >/dev/null 2>&1; then
        openssl dgst -md5 -binary "$1" | base64
    else
        md5sum "$1" | cut -d' ' -f1 | xxd -r -p | base64
    fi
}

major() {
    grep -oE '[0-9]+\.[0-9]+\.[0-9]+\.[0-9]+' | head -n1 | cut -d. -f1
}

for tool in curl jq unzip; do
    command -v "$tool" >/dev/null 2>&1 || die "needs $tool"
done

chrome="$(find_chrome)"
version="$("$chrome" --version | grep -oE '[0-9]+\.[0-9]+\.[0-9]+\.[0-9]+' | head -n1)"
[ -n "$version" ] || die "cannot read the version of $chrome"
want_major="${version%%.*}"
plat="$(platform)"
link="$cache/chromedriver"

# Cached and still good: same major as Chrome and the recorded checksum still matches.
if [ -x "$link" ] && [ -f "$link.md5" ]; then
    zip="$(cat "$link.zip-path" 2>/dev/null || true)"
    have_major="$("$link" --version | major)"
    if [ "$have_major" = "$want_major" ] && [ -f "$zip" ] && [ "$(md5_base64 "$zip")" = "$(cat "$link.md5")" ]; then
        echo "$link"
        exit 0
    fi
fi

mkdir -p "$cache"
listing="$cache/known-good-versions.json"
curl -fsSL -o "$listing" "$json_url"
url="$(jq -r --arg v "$version" --arg p "$plat" \
    '.versions[] | select(.version == $v) | .downloads.chromedriver[]? | select(.platform == $p) | .url' \
    "$listing")"
if [ -z "$url" ]; then
    url="$(jq -r --arg m "$want_major." --arg p "$plat" \
        '[.versions[] | select(.version | startswith($m)) | select(.downloads.chromedriver != null)]
         | last | .downloads.chromedriver[] | select(.platform == $p) | .url' "$listing")"
fi
if [ -z "$url" ] || [ "$url" = null ]; then
    die "no chromedriver $want_major for $plat in Chrome for Testing"
fi
driver_version="$(echo "$url" | major)"
build="$(echo "$url" | grep -oE '[0-9]+\.[0-9]+\.[0-9]+\.[0-9]+' | head -n1)"

dir="$cache/$build-$plat"
zip="$dir/chromedriver.zip"
mkdir -p "$dir"
expected="$(curl -fsSI "$url" | tr -d '\r' | sed -n 's/^x-goog-hash: md5=//Ip' | head -n1)"
[ -n "$expected" ] || die "no MD5 from $url"
if [ ! -f "$zip" ] || [ "$(md5_base64 "$zip")" != "$expected" ]; then
    curl -fsSL -o "$zip.part" "$url"
    mv "$zip.part" "$zip"
fi
actual="$(md5_base64 "$zip")"
[ "$actual" = "$expected" ] || die "checksum mismatch for $url: $actual, expected $expected"
rm -rf "$dir/unpacked"
unzip -q -o "$zip" -d "$dir/unpacked"
driver="$(find "$dir/unpacked" -type f -name chromedriver | head -n1)"
[ -x "$driver" ] || die "no chromedriver in $zip"
have_major="$("$driver" --version | major)"
if [ "$have_major" != "$want_major" ] || [ "$driver_version" != "$want_major" ]; then
    die "chromedriver $have_major does not match Chrome $want_major"
fi

ln -sfn "$driver" "$link"
echo "$expected" >"$link.md5"
echo "$zip" >"$link.zip-path"
echo "$link"

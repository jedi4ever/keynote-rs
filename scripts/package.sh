#!/bin/sh
# Packs a built `kn` binary with its licences into dist/kn-<target>.tar.gz.
#
# Usage: scripts/package.sh BINARY TARGET
#   BINARY  the built executable (e.g. target/x86_64-unknown-linux-musl/release/kn)
#   TARGET  the name in the archive (x86_64-unknown-linux-musl, universal2-apple-darwin, ...)
#
# The archive holds kn-<target>/{kn, README.md, LICENSE, NOTICE, THIRD-PARTY-LICENSES.md};
# the file name carries no version so .../releases/latest/download/kn-<target>.tar.gz works.
set -eu

binary=$1
target=$2
name="kn-$target"
root=$(cd "$(dirname "$0")/.." && pwd)
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT

mkdir -p "$stage/$name" "$root/dist"
cp "$binary" "$stage/$name/kn"
chmod 755 "$stage/$name/kn"
cp "$root/README.md" "$root/LICENSE" "$root/NOTICE" "$stage/$name/"
(cd "$root" && python3 scripts/rust_third_party_licenses.py "$stage/$name/THIRD-PARTY-LICENSES.md")
tar -C "$stage" -czf "$root/dist/$name.tar.gz" "$name"
echo "dist/$name.tar.gz"

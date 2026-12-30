#!/bin/sh
# Cross-compiles `kn` for macOS (one universal binary: arm64 + x86_64) from Linux or macOS with
# cargo-zigbuild and Zig, and packs it like a release: dist/kn-universal2-apple-darwin.tar.gz.
# No Apple SDK is needed: every dependency is pure Rust and links only libSystem.
#
# Needs: rustup targets aarch64-apple-darwin and x86_64-apple-darwin, cargo-zigbuild
# (`cargo install --locked cargo-zigbuild`) and `zig` on PATH (or ZIG=path to it).
# The binary is not signed: on a Mac, `xattr -d com.apple.quarantine kn` if Gatekeeper complains
# after a browser download (curl downloads are not quarantined).
set -eu

target=universal2-apple-darwin
if [ -n "${ZIG:-}" ]; then
	PATH="$(dirname "$ZIG"):$PATH"
fi
for tool in zig cargo-zigbuild; do
	command -v "$tool" >/dev/null || {
		echo "build-macos: '$tool' not found" >&2
		exit 1
	}
done
for triple in aarch64-apple-darwin x86_64-apple-darwin; do
	if command -v rustup >/dev/null && ! rustup target list --installed | grep -qx "$triple"; then
		echo "build-macos: run 'rustup target add $triple'" >&2
		exit 1
	fi
done

# Oldest macOS it runs on: 11 (Big Sur, the first with Apple silicon); Zig would stamp 13.0.
export MACOSX_DEPLOYMENT_TARGET="${MACOSX_DEPLOYMENT_TARGET:-11.0}"
root=$(pwd)
# rustc warns that `xcrun` is missing: harmless, Zig ships the libSystem stubs.
cargo zigbuild --release --locked -p keynote-cli --target "$target" \
	--config "build.rustflags=['--remap-path-prefix=$root=.', '--remap-path-prefix=$HOME/.cargo=~/.cargo']"
sh scripts/package.sh "target/$target/release/kn" "$target"

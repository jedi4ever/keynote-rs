#!/bin/sh
# Installs `kn` (keynote-rs) from a GitHub release.
#
#   curl -fsSL https://raw.githubusercontent.com/jedi4ever/keynote-rs/main/install.sh | sh
#
# Environment:
#   KN_VERSION      release tag to install (default: latest), e.g. v1.1.0
#   KN_INSTALL_DIR  where to put `kn` (default: $HOME/.local/bin)
#   KN_BASE_URL     download from this URL instead of GitHub (mirrors, testing)
#
# Linux (x86_64, arm64; static binaries) and macOS (Intel and Apple silicon). The download
# is checked against the release's SHA256SUMS before anything is installed. When the plain
# download fails (e.g. a private repository) and the GitHub CLI `gh` is logged in, it is
# used instead.
set -eu

REPO=jedi4ever/keynote-rs
VERSION=${KN_VERSION:-latest}
INSTALL_DIR=${KN_INSTALL_DIR:-$HOME/.local/bin}

say() { printf 'kn install: %s\n' "$*" >&2; }
fail() {
	say "error: $*"
	exit 1
}

target() {
	os=$(uname -s)
	arch=$(uname -m)
	case "$os" in
	Linux)
		case "$arch" in
		x86_64 | amd64) echo x86_64-unknown-linux-musl ;;
		aarch64 | arm64) echo aarch64-unknown-linux-musl ;;
		*) fail "no build for Linux on $arch" ;;
		esac
		;;
	Darwin) echo universal2-apple-darwin ;;
	*) fail "no build for $os (Linux and macOS only)" ;;
	esac
}

base_url() {
	if [ -n "${KN_BASE_URL:-}" ]; then
		echo "$KN_BASE_URL"
	elif [ "$VERSION" = latest ]; then
		echo "https://github.com/$REPO/releases/latest/download"
	else
		echo "https://github.com/$REPO/releases/download/$VERSION"
	fi
}

fetch() { # URL FILE
	if command -v curl >/dev/null 2>&1; then
		curl -fsSL --retry 3 -o "$2" "$1"
	elif command -v wget >/dev/null 2>&1; then
		wget -q -O "$2" "$1"
	else
		fail "needs curl or wget"
	fi
}

download() { # ASSET DIR
	url="$(base_url)/$1"
	if fetch "$url" "$2/$1" && fetch "$(base_url)/SHA256SUMS" "$2/SHA256SUMS"; then
		return 0
	fi
	if [ -n "${KN_BASE_URL:-}" ] || ! command -v gh >/dev/null 2>&1; then
		fail "could not download $url"
	fi
	say "plain download failed; trying the GitHub CLI (gh)"
	tag=$VERSION
	[ "$tag" = latest ] && tag=$(gh release view -R "$REPO" --json tagName -q .tagName)
	gh release download "$tag" -R "$REPO" -p "$1" -p SHA256SUMS -D "$2" --clobber ||
		fail "could not download $1 (release $tag)"
}

verify() { # ASSET DIR
	expected=$(awk -v f="$1" '$2 == f || $2 == "*" f { print $1 }' "$2/SHA256SUMS")
	[ -n "$expected" ] || fail "$1 is not listed in SHA256SUMS"
	if command -v sha256sum >/dev/null 2>&1; then
		actual=$(sha256sum "$2/$1" | awk '{ print $1 }')
	elif command -v shasum >/dev/null 2>&1; then
		actual=$(shasum -a 256 "$2/$1" | awk '{ print $1 }')
	else
		fail "needs sha256sum or shasum to check the download"
	fi
	[ "$expected" = "$actual" ] || fail "checksum mismatch for $1"
}

main() {
	target=$(target)
	asset="kn-$target.tar.gz"
	work=$(mktemp -d)
	trap 'rm -rf "$work"' EXIT
	say "downloading $asset ($VERSION)"
	download "$asset" "$work"
	verify "$asset" "$work"
	tar -xzf "$work/$asset" -C "$work"
	mkdir -p "$INSTALL_DIR"
	cp "$work/kn-$target/kn" "$INSTALL_DIR/kn.new"
	chmod 755 "$INSTALL_DIR/kn.new"
	mv "$INSTALL_DIR/kn.new" "$INSTALL_DIR/kn"
	say "installed $("$INSTALL_DIR/kn" --version) to $INSTALL_DIR/kn"
	case ":$PATH:" in
	*":$INSTALL_DIR:"*) ;;
	*) say "add $INSTALL_DIR to your PATH, e.g.: export PATH=\"$INSTALL_DIR:\$PATH\"" ;;
	esac
}

main "$@"

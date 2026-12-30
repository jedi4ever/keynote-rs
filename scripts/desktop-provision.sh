#!/usr/bin/env bash
# Provisions the Ubuntu 22.04 build root for the Linux desktop app (docs/desktop.md); run
# as root inside it by scripts/desktop-docker.sh setup. Installs WebKitGTK 4.1 and the
# bundler's tools, Xvfb and ImageMagick for the launch test, Rust (stable, clippy, rustfmt,
# wasm32 target) under /opt/rust, wasm-bindgen-cli at the version in Cargo.lock and Node
# (for the Tauri CLI) under /opt/node, and a passwd entry for the build user.
#
#   scripts/desktop-provision.sh UID GID WASM_BINDGEN_VERSION
set -euo pipefail

uid=$1
gid=$2
wasm_bindgen=$3
node_version=v22.24.0
node_sha256=d97f6cf3dcda8aac8401ffc168b0e6b6debb387a10816752e40e4bc88de33fa2
jobs=${CARGO_BUILD_JOBS:-6}

export DEBIAN_FRONTEND=noninteractive
apt-get update -q
apt-get install -y -q --no-install-recommends \
    ca-certificates curl xz-utils git file build-essential pkg-config python3 \
    libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev libxdo-dev libssl-dev \
    patchelf xvfb xauth dbus-x11 imagemagick shared-mime-info desktop-file-utils \
    fonts-dejavu-core >/dev/null
apt-get clean
rm -rf /var/lib/apt/lists/*

export RUSTUP_HOME=/opt/rust/rustup CARGO_HOME=/opt/rust/cargo
if [ ! -x /opt/rust/cargo/bin/cargo ]; then
    curl -fsSL https://sh.rustup.rs | sh -s -- -y -q --no-modify-path --profile minimal \
        --default-toolchain stable -c clippy,rustfmt -t wasm32-unknown-unknown
fi
if [ "$(/opt/rust/cargo/bin/wasm-bindgen --version 2>/dev/null | awk '{print $2}')" != "$wasm_bindgen" ]; then
    CARGO_TARGET_DIR=/tmp/wasm-bindgen-build /opt/rust/cargo/bin/cargo install -q --locked \
        -j "$jobs" wasm-bindgen-cli --version "$wasm_bindgen"
    rm -rf /tmp/wasm-bindgen-build /opt/rust/cargo/registry
fi
chmod -R a+rX /opt/rust

if [ ! -x /opt/node/bin/node ]; then
    tarball=/tmp/node-$node_version-linux-x64.tar.xz
    curl -fsSL -o "$tarball" "https://nodejs.org/dist/$node_version/node-$node_version-linux-x64.tar.xz"
    echo "$node_sha256  $tarball" | sha256sum -c --quiet
    mkdir -p /opt/node
    tar -xJf "$tarball" -C /opt/node --strip-components 1
    rm "$tarball"
fi

if ! grep -q "^build:" /etc/passwd; then
    echo "build:x:$uid:$gid:desktop build:/home/build:/bin/bash" >>/etc/passwd
    grep -q ":$gid:" /etc/group || echo "build:x:$gid:" >>/etc/group
fi
echo "provisioned: $(/opt/rust/cargo/bin/rustc --version), wasm-bindgen $wasm_bindgen, node $node_version," \
    "webkit2gtk $(pkg-config --modversion webkit2gtk-4.1)"

#!/usr/bin/env bash
# Builds, lints, bundles and launch-tests the Linux desktop app in Docker, for machines
# without webkit2gtk (docs/desktop.md, ADR 0018).
#
#   scripts/desktop-docker.sh [setup|icons|web|check|bundle|launch|all|clean]...   (default: all)
#
# The build root is an Ubuntu 22.04 base tree (the oldest runner the release builds on)
# unpacked into BUILD_DIR/rootfs and bind-mounted as /usr, /etc, /var and /opt of a
# throw-away container from the small alpine image: everything Docker would otherwise keep
# in its image store (WebKitGTK, Rust, Node, cargo caches, build output) stays in BUILD_DIR,
# on a disk of your choosing. Steps:
#   setup   unpack the checksum-pinned base tree and provision it (scripts/desktop-provision.sh)
#   icons   regenerates desktop/icons from icons/icon-source.png (`tauri icon`)
#   web     scripts/build-web.sh (web/dist)
#   check   desktop/dist, rustfmt, clippy (pedantic, -D warnings), unit tests
#   bundle  the .deb and the AppImage; checks the .deb's contents and its .desktop entry
#   launch  starts the packaged app under Xvfb with public corpus decks (scripts/desktop-launch-test.sh)
#   all     setup web check bundle launch
#   clean   removes BUILD_DIR (its files belong to root, so through a container) and
#           desktop/target, desktop/dist and desktop/gen
# Environment: KEYNOTE_DESKTOP_BUILD_DIR (default target/desktop-build), KEYNOTE_DESKTOP_CPUS
# (6; also cargo's -j), KEYNOTE_DESKTOP_BASE_IMAGE (alpine:latest). Bundles and screenshots
# land in BUILD_DIR/out.
set -euo pipefail
cd "$(dirname "$0")/.."

dir=${KEYNOTE_DESKTOP_BUILD_DIR:-$PWD/target/desktop-build}
cpus=${KEYNOTE_DESKTOP_CPUS:-6}
base=${KEYNOTE_DESKTOP_BASE_IMAGE:-alpine:latest}
tarball=ubuntu-base-22.04.5-base-amd64.tar.gz
tarball_sha256=242cd8898b33ea806ef5f13b1076ed7c76f9f989d18384452f7166692438ff1a
mkdir -p "$dir"
dir=$(cd "$dir" && pwd)
root=$dir/rootfs

# run NAME USER COMMAND...: COMMAND in the Ubuntu tree, the repository at /src.
run() {
    local name=$1 user=$2
    shift 2
    mkdir -p "$dir/home" "$dir/tmp" "$dir/out"
    chmod 1777 "$dir/tmp" # apt and Xvfb use /tmp as other users
    docker run --rm --name "keynote-desktop-$name-$$" --cpus "$cpus" --user "$user" \
        -v "$root/usr:/usr" -v "$root/etc:/etc" -v "$root/var:/var" -v "$root/opt:/opt" \
        -v "$root/usr/bin:/bin" -v "$root/usr/sbin:/sbin" -v "$root/usr/lib:/lib" \
        -v "$root/usr/lib64:/lib64" -v "$dir/home:/home/build" -v "$dir/tmp:/tmp" \
        -v "$dir/out:/out" -v "$PWD:/src" -w /src \
        -e HOME=/home/build -e CARGO_HOME=/home/build/cargo -e RUSTUP_HOME=/opt/rust/rustup \
        -e PATH=/opt/rust/cargo/bin:/opt/node/bin:/usr/sbin:/usr/bin:/sbin:/bin \
        -e npm_config_cache=/home/build/npm -e CARGO_BUILD_JOBS="$cpus" \
        -e CARGO_INCREMENTAL=0 -e CARGO_PROFILE_DEV_DEBUG=0 -e CARGO_PROFILE_TEST_DEBUG=0 \
        -e CARGO_PROFILE_RELEASE_LTO=thin -e CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 \
        -e APPIMAGE_EXTRACT_AND_RUN=1 -e NO_STRIP=1 \
        --entrypoint /usr/bin/bash "$base" -c "$*"
}

# as_root COMMAND...: in the alpine image itself, with BUILD_DIR at /b (unpack, clean).
as_root() {
    docker run --rm --name "keynote-desktop-root-$$" --cpus "$cpus" -v "$dir:/b" "$base" sh -c "$*"
}

setup() {
    if [ ! -x "$root/usr/bin/bash" ]; then
        curl -fsSL -o "$dir/$tarball" \
            "https://cdimage.ubuntu.com/ubuntu-base/releases/22.04/release/$tarball"
        echo "$tarball_sha256  $dir/$tarball" | sha256sum -c --quiet
        as_root "mkdir -p /b/rootfs && tar -xzf /b/$tarball -C /b/rootfs && rm /b/$tarball"
    fi
    local wasm_bindgen
    wasm_bindgen=$(sed -n '/^name = "wasm-bindgen"$/{n;s/^version = "\(.*\)"$/\1/p;}' Cargo.lock)
    run setup 0:0 scripts/desktop-provision.sh "$(id -u)" "$(id -g)" "$wasm_bindgen"
}

check="scripts/build-desktop-frontend.sh && cd desktop && cargo fmt -- --check \
    && cargo clippy --locked --all-targets -- -D warnings && cargo test --locked --quiet"
bundle="cd desktop && npx --yes @tauri-apps/cli@2.13.1 build --ci --bundles deb,appimage \
    && cd target/release/bundle && ls -l deb/*.deb appimage/*.AppImage \
    && dpkg -c deb/*.deb | grep -E 'bin/keynote-viewer|applications|icons/hicolor/128' \
    && dpkg-deb --fsys-tarfile deb/*.deb | tar -xO --wildcards '*.desktop' \
    && cp deb/*.deb appimage/*.AppImage /out/"
# The bundle icons from the drawn source (tools/desktop/draw_icon.py); only the ones
# tauri.conf.json lists are kept.
icons="cd desktop && npx --yes @tauri-apps/cli@2.13.1 icon icons/icon-source.png -o /tmp/icons \
    && cp /tmp/icons/{32x32.png,128x128.png,128x128@2x.png,icon.icns,icon.ico,icon.png} icons/ \
    && rm -rf /tmp/icons && ls -l icons"

steps=("$@")
[ ${#steps[@]} -gt 0 ] || steps=(all)
for step in "${steps[@]}"; do
    case "$step" in
        setup) setup ;;
        icons) run icons "$(id -u):$(id -g)" "$icons" ;;
        web) run web "$(id -u):$(id -g)" scripts/build-web.sh ;;
        check) run check "$(id -u):$(id -g)" "$check" ;;
        bundle) run bundle "$(id -u):$(id -g)" "$bundle" ;;
        launch) run launch "$(id -u):$(id -g)" scripts/desktop-launch-test.sh ;;
        all) "$0" setup web check bundle launch ;;
        clean)
            as_root "rm -rf /b/rootfs /b/home /b/tmp /b/out"
            rmdir "$dir" 2>/dev/null || true
            # What the steps wrote into the repository (cargo, Tauri), owned by you.
            rm -rf desktop/target desktop/dist desktop/gen
            ;;
        *)
            echo "unknown step $step (setup, icons, web, check, bundle, launch, all, clean)" >&2
            exit 2
            ;;
    esac
done

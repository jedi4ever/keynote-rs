#!/usr/bin/env bash
# Builds the static web player into web/dist (docs/web-player.md, ADR 0017): the wasm module
# (cargo profile wasm-web), its JavaScript glue (wasm-bindgen --target no-modules, at the
# version in Cargo.lock), wasm-opt -Oz when it is installed, the page's own files and
# kn serve's viewer.js. Everything is relative to index.html, so the folder works from any
# URL, from file:// and inside a desktop shell. Prints sizes.
set -euo pipefail
cd "$(dirname "$0")/.."

out=web/dist
profile="wasm-web"
wasm=target/wasm32-unknown-unknown/$profile/keynote_wasm.wasm
wasm_opt=${WASM_OPT:-wasm-opt}

want=$(sed -n '/^name = "wasm-bindgen"$/{n;s/^version = "\(.*\)"$/\1/p;}' Cargo.lock)
have=$(wasm-bindgen --version 2>/dev/null | awk '{print $2}' || true)
if [ "$want" != "$have" ]; then
    echo "need wasm-bindgen-cli $want (found '${have:-none}'):" >&2
    echo "  cargo install --locked wasm-bindgen-cli --version $want" >&2
    exit 1
fi

cargo build --quiet --locked -p keynote-wasm --target wasm32-unknown-unknown --profile "$profile"
rm -rf "$out"
mkdir -p "$out/pkg" "$out/lib"
# no-modules: classic scripts, because module scripts do not load from file://.
wasm-bindgen --target no-modules --no-typescript --out-dir "$out/pkg" "$wasm"

module="$out/pkg/keynote_wasm_bg.wasm"
if command -v "$wasm_opt" >/dev/null; then
    "$wasm_opt" -Oz --strip-debug --strip-producers "$module" -o "$module.opt"
    mv "$module.opt" "$module"
else
    echo "note: $wasm_opt not found; the module is not post-optimised (docs/web-player.md)" >&2
fi
# For file:// only (fetch cannot read local files): the module as base64 in a classic script.
{
    printf 'self.KEYNOTE_WASM_BASE64 = "'
    base64 -w0 "$module"
    printf '";\n'
} >"$module.js"

cp web/src/index.html web/src/style.css web/src/app.js web/src/embed.js "$out/"
cp web/src/lib/*.js "$out/lib/"
# The viewer kn serve uses, unchanged (keyboard, present mode with builds, grid, notes):
# tabs.js, viewer_builds.js then viewer.js, as keynote-render's VIEWER_JS.
cat crates/keynote-render/src/tabs.js crates/keynote-render/src/viewer_builds.js \
  crates/keynote-render/src/viewer.js >"$out/viewer.js"
# The module holds Rust crates: their licences travel with it.
cp LICENSE NOTICE "$out/"
python3 scripts/rust_third_party_licenses.py "$out/THIRD-PARTY-LICENSES.md" keynote-wasm
# No Jekyll on GitHub Pages: serve the folder as it is.
touch "$out/.nojekyll"

echo "web/dist:"
for file in "$module" "$module.js" "$out/pkg/keynote_wasm.js" "$out"/*.js "$out"/*.html "$out"/*.css; do
    bytes=$(wc -c <"$file")
    gzipped=$(gzip -9 -c "$file" | wc -c)
    printf '  %-34s %9d bytes  %9d gzipped\n' "${file#"$out"/}" "$bytes" "$gzipped"
done
total=$(du -sb "$out" | cut -f1)
echo "  total $total bytes"

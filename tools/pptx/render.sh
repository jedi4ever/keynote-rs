#!/usr/bin/env bash
# render.sh IN.pptx OUTDIR [WIDTH] [--png-only]
# Renders IN.pptx with ONLYOFFICE's converter (x2t, from setup.sh) inside a throwaway
# container into OUTDIR/deck.pdf and OUTDIR/slide-N.png (N from 1, WIDTH pixels wide,
# default 1920, the slide's aspect kept). Exit 1 when ONLYOFFICE cannot read the file,
# 3 when the converter is not installed, 2 on a usage error.
# ONLYOFFICE is lenient (a slide whose XML is cut in half renders blank with exit 0):
# check.sh runs the package and schema checks beside it; they are the gate.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
OO="${OO_DIR:-${PPTX_TOOLS:-$here/vendor}/oo}"
IMAGE="${OO_IMAGE:-debian:bookworm-slim}"
usage="usage: render.sh IN.pptx OUTDIR [WIDTH] [--png-only]"
if [ "${1:-}" = "--version" ]; then [ -x "$OO/x2t" ] && echo "x2t in $OO" && exit 0; exit 3; fi
in="${1:?$usage}"
out="${2:?$usage}"
width="${3:-1920}"
png_only="${4:-}"
[ -x "$OO/x2t" ] || { echo "ONLYOFFICE x2t not found under $OO: run tools/pptx/setup.sh" >&2; exit 3; }
[ -f "$in" ] || { echo "no such file: $in" >&2; exit 2; }
OO="$(readlink -f "$OO")"
mkdir -p "$out"
out="$(cd "$out" && pwd)"
job="$(mktemp -d "${TMPDIR:-/tmp}/pptx-render.XXXXXX")"
trap 'rm -rf "$job"' EXIT
cp "$in" "$job/in.pptx"

# Slide size (EMU) from ppt/presentation.xml, so the PNGs keep the slide's aspect.
size="$(unzip -p "$job/in.pptx" ppt/presentation.xml 2>/dev/null | grep -o '<p:sldSz[^>]*>' || true)"
cx="$(echo "$size" | sed -nE 's/.*cx="([0-9]+)".*/\1/p')"
cy="$(echo "$size" | sed -nE 's/.*cy="([0-9]+)".*/\1/p')"
if [ -n "$cx" ] && [ -n "$cy" ] && [ "$cx" -gt 0 ]; then height=$((width * cy / cx)); else height=$((width * 9 / 16)); fi

params() { # $1 = output name, $2 = format code, $3 = extra XML
  cat > "$job/$1.xml" <<EOF
<?xml version="1.0" encoding="utf-8"?>
<TaskQueueDataConvert>
<m_sFileFrom>/job/in.pptx</m_sFileFrom>
<m_nFormatFrom>129</m_nFormatFrom>
<m_sFileTo>/job/$1</m_sFileTo>
<m_nFormatTo>$2</m_nFormatTo>
<m_sAllFontsPath>/opt/oo/sdkjs/common/AllFonts.js</m_sAllFontsPath>
<m_sFontDir>/opt/oo/sdkjs/common</m_sFontDir>
<m_sTempDir>/job/tmp</m_sTempDir>
<m_bIsNoBase64>true</m_bIsNoBase64>
$3
</TaskQueueDataConvert>
EOF
}
mkdir -p "$job/tmp"
# 513 = PDF; 1029 = images: format 4 PNG, aspect 1 fits WIDTH x HEIGHT, every slide, zipped.
params deck.pdf 513 ""
params slides.zip 1029 "<m_oThumbnail><format>4</format><aspect>1</aspect><first>false</first><zip>true</zip><width>$width</width><height>$height</height></m_oThumbnail>"
jobs=(slides.zip)
[ "$png_only" = "--png-only" ] || jobs=(deck.pdf slides.zip)

run_x2t() {
  docker run --rm --network none -u "$(id -u):$(id -g)" \
    -v "$OO:/opt/oo:ro" -v "$job:/job" -v /usr/share/fonts:/usr/share/fonts:ro \
    -e LD_LIBRARY_PATH=/opt/oo -e HOME=/tmp "$IMAGE" \
    sh -c "cd /opt/oo && timeout 120 ./x2t /job/$1" 2>&1
}
for p in "${jobs[@]}"; do
  set +e; msg="$(run_x2t "$p.xml")"; rc=$?; set -e
  if [ "$rc" -ne 0 ] || [ ! -s "$job/$p" ]; then
    echo "ONLYOFFICE could not convert $(basename "$in") to $p: x2t exit $rc" >&2
    [ -n "$msg" ] && echo "$msg" >&2
    exit 1
  fi
done
rm -f "$out"/slide-*.png
[ -f "$job/deck.pdf" ] && cp "$job/deck.pdf" "$out/deck.pdf"
mkdir -p "$job/png"
unzip -q -o "$job/slides.zip" -d "$job/png"
n=0
while IFS= read -r f; do
  n=$((n + 1))
  cp "$job/png/$f" "$out/slide-$n.png"
done < <(find "$job/png" -maxdepth 1 -name '*.png' -printf '%f\n' | sort -V)
echo "$n"

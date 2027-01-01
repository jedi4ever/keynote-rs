#!/usr/bin/env bash
# setup.sh [--oo-from DIR] : fetches the two outside checkers of kn pptx into a git-ignored
# folder (PPTX_TOOLS, default tools/pptx/vendor):
#   xsd/  the ECMA-376 5th edition Part 4 Transitional schemas (from Ecma International)
#   oo/   ONLYOFFICE Document Builder, whose converter (x2t) renders a pptx to PDF and PNG
# ONLYOFFICE is AGPL: it is run as a separate program inside a throwaway container
# (debian:bookworm-slim), never linked or shipped. Neither checker is part of `make check`.
# --oo-from DIR links an already unpacked Document Builder (the folder holding x2t, with
# its font cache built) instead of downloading the 78 MB tarball.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
dest="${PPTX_TOOLS:-$here/vendor}"
oo_from=""
if [ "${1:-}" = "--oo-from" ]; then oo_from="${2:?--oo-from needs a folder}"; fi
oo_version="${OO_VERSION:-v10.0.5}"
image="${OO_IMAGE:-debian:bookworm-slim}"
ecma="https://ecma-international.org/wp-content/uploads/ECMA-376-4_5th_edition_december_2016.zip"
ecma_sha="bd25da1109f73762356596918bf5ff8b74a1331642dba5f1c1d1dfc6bed34ecd"
mkdir -p "$dest"
df -h "$dest" | tail -1

if [ ! -f "$dest/xsd/pml.xsd" ]; then
  echo "fetching the ECMA-376 Part 4 schemas"
  tmp="$(mktemp -d "${TMPDIR:-/tmp}/pptx-xsd.XXXXXX")"
  trap 'rm -rf "$tmp"' EXIT
  curl -sSL -o "$tmp/part4.zip" "$ecma"
  echo "$ecma_sha  $tmp/part4.zip" | sha256sum -c --quiet
  unzip -q -o "$tmp/part4.zip" OfficeOpenXML-XMLSchema-Transitional.zip -d "$tmp"
  mkdir -p "$dest/xsd"
  unzip -q -o "$tmp/OfficeOpenXML-XMLSchema-Transitional.zip" -d "$dest/xsd"
  # Erratum: the schema types buSzPct/@val as the "25%" string form only, while Office
  # writes (and reads) the integer form 100000. Accept both.
  sed -i 's|name="val" type="ST_TextBulletSizePercent"|name="val" type="ST_TextBulletSize"|' "$dest/xsd/dml-main.xsd"
  grep -q 'name="val" type="ST_TextBulletSize"' "$dest/xsd/dml-main.xsd"
fi
echo "schemas: $dest/xsd"

if [ -n "$oo_from" ]; then
  [ -x "$oo_from/x2t" ] || { echo "no x2t in $oo_from" >&2; exit 1; }
  rm -f "$dest/oo"
  ln -s "$(cd "$oo_from" && pwd)" "$dest/oo"
elif [ ! -x "$dest/oo/x2t" ]; then
  echo "fetching ONLYOFFICE Document Builder $oo_version (78 MB, 238 MB unpacked)"
  url="https://github.com/ONLYOFFICE/DocumentBuilder/releases/download/$oo_version"
  mkdir -p "$dest/unpacked"
  curl -sSL "$url/onlyoffice-documentbuilder-linux-x86_64.tar.xz" | tar xJ -C "$dest/unpacked"
  ln -sfn unpacked/opt/onlyoffice/documentbuilder "$dest/oo"
fi
if [ ! -f "$dest/oo/sdkjs/common/AllFonts.js" ]; then
  # x2t needs a font cache; docbuilder writes it on its first run.
  work="$(mktemp -d "${TMPDIR:-/tmp}/pptx-fonts.XXXXXX")"
  printf 'builder.CreateFile("pptx");\nbuilder.CloseFile();\n' > "$work/gen.docbuilder"
  docker run --rm --network none -u "$(id -u):$(id -g)" -v "$(readlink -f "$dest/oo"):/opt/oo" \
    -v "$work:/work" -v /usr/share/fonts:/usr/share/fonts:ro -e LD_LIBRARY_PATH=/opt/oo -e HOME=/tmp \
    "$image" sh -c 'cd /opt/oo && ./docbuilder /work/gen.docbuilder' || true
  rm -rf "$work"
fi
[ -f "$dest/oo/sdkjs/common/AllFonts.js" ] || { echo "ONLYOFFICE font cache missing" >&2; exit 1; }
echo "ONLYOFFICE: $dest/oo ($("$here/render.sh" --version 2>/dev/null || echo "x2t present"))"

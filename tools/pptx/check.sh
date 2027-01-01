#!/usr/bin/env bash
# check.sh FILE.pptx [OUTDIR]
# The outside checks of a written pptx (tools/pptx/setup.sh installs them):
#   1. package: every XML part well-formed, every relationship resolves, every part has a
#      content type, every listed slide is reachable (package_check.py);
#   2. schema: PresentationML parts valid against the ECMA-376 Transitional schemas
#      (schema_check.py; PowerPoint refuses out-of-order or unknown elements);
#   3. render: ONLYOFFICE draws a PDF and a PNG per slide into OUTDIR (render.sh), and the
#      page count must equal the slides listed.
# Exit 0 all passed; 1 ONLYOFFICE could not read it; 4 rendered but a strict check
# failed (renders kept); 3 a checker is not installed; 2 usage.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
tools="${PPTX_TOOLS:-$here/vendor}"
in="${1:?usage: check.sh FILE.pptx [OUTDIR]}"
out="${2:-${in%.pptx}-render}"
[ -f "$in" ] || { echo "no such file: $in" >&2; exit 2; }
[ -f "$tools/xsd/pml.xsd" ] || { echo "schemas not installed: run tools/pptx/setup.sh" >&2; exit 3; }
strict=0
python3 "$here/package_check.py" "$in" >&2 || strict=1
uvx -q --with lxml python "$here/schema_check.py" "$tools/xsd" "$in" >&2 || strict=1
set +e
pngs="$("$here/render.sh" "$in" "$out" 1280)"
rc=$?
set -e
[ "$rc" -eq 0 ] || exit "$rc"
listed="$(unzip -p "$in" ppt/presentation.xml | grep -o '<p:sldId ' | wc -l)"
pages="$(pdfinfo "$out/deck.pdf" 2>/dev/null | awk '/^Pages:/{print $2}')"
if [ "$pngs" -ne "$listed" ] || [ "${pages:-0}" -ne "$listed" ]; then
  echo "page count: $listed slides listed, PDF has ${pages:-?} pages, $pngs PNGs" >&2
  strict=1
fi
if [ "$strict" -ne 0 ]; then
  echo "$(basename "$in"): ONLYOFFICE opened it but a strict check failed (renders in $out)" >&2
  exit 4
fi
echo "ok: $(basename "$in"): package and schema clean, $pages pages rendered into $out"

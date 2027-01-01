#!/usr/bin/env bash
# check_decks.sh [KN] : `make pptx-check`. Runs the outside checks (check.sh: package,
# ECMA-376 schema, ONLYOFFICE render) on
#   1. the pptx-writer examples, one file per feature group;
#   2. every public corpus deck converted with `kn pptx` (KN, default target/debug/kn).
# Prints counts: decks listed, converted, package and schema clean, rendered. Skips with
# one line when the checkers are not installed (tools/pptx/setup.sh); exits 1 when any
# file fails a check. Not part of `make check` (Docker and an AGPL program).
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/../.." && pwd)"
tools="${PPTX_TOOLS:-$here/vendor}"
if [ ! -f "$tools/xsd/pml.xsd" ] || ! "$here/render.sh" --version >/dev/null 2>&1; then
  echo "pptx-check: skipped, the checkers are not installed (run tools/pptx/setup.sh)"
  exit 0
fi
kn="${1:-$root/target/debug/kn}"
work="$(mktemp -d "${TMPDIR:-/tmp}/pptx-check.XXXXXX")"
trap 'rm -rf "$work"' EXIT
failed=0

examples=0
for example in text pictures shapes tables slides media; do
  (cd "$root" && cargo run -q -p pptx-writer --example "$example" -- "$work/$example.pptx" >/dev/null)
  if "$here/check.sh" "$work/$example.pptx" "$work/render" >/dev/null 2>"$work/err"; then
    examples=$((examples + 1))
  else
    echo "example $example: $(head -3 "$work/err")"
    failed=1
  fi
done
echo "pptx-writer examples: $examples of 6 clean"

decks="$root/corpus/libetonyek-test/testset/Keynote"
if [ ! -d "$decks" ] || ! "$kn" help pptx >/dev/null 2>&1; then
  echo "pptx-check: decks skipped (no corpus, or $kn has no pptx command)"
  exit "$failed"
fi
listed=0 converted=0 clean=0 rendered=0 unreadable=0
: > "$work/left-out"
while IFS= read -r deck; do
  listed=$((listed + 1))
  if ! "$kn" pptx -o "$work/deck.pptx" "$decks/$deck" >/dev/null 2>>"$work/left-out"; then
    continue
  fi
  converted=$((converted + 1))
  set +e
  "$here/check.sh" "$work/deck.pptx" "$work/render" >/dev/null 2>"$work/err"
  rc=$?
  set -e
  case "$rc" in
    0) clean=$((clean + 1)); rendered=$((rendered + 1)) ;;
    4) rendered=$((rendered + 1)); failed=1; echo "$deck: strict check failed: $(head -2 "$work/err")" ;;
    *) unreadable=$((unreadable + 1)); failed=1; echo "$deck: ONLYOFFICE could not read it (exit $rc)" ;;
  esac
  rm -f "$work/deck.pptx"
done < <(cd "$decks" && find . -mindepth 2 -maxdepth 2 -name '*.key' | sed 's|^\./||' | sort)
echo "public decks: $listed listed, $converted converted, $clean package and schema clean, $rendered rendered by ONLYOFFICE, $unreadable not readable"
echo "not carried over (summed over the decks):"
grep -o 'not carried over: .*' "$work/left-out" | sed 's/not carried over: //' | tr ',' '\n' \
  | sed -E 's/^ +//' | awk '{n=$1; $1=""; sub(/^ /, ""); sum[$0]+=n} END {for (k in sum) print "  " sum[k], k}' | sort -rn
exit "$failed"

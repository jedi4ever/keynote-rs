#!/usr/bin/env bash
# Fetches the public test corpus into corpus/ (gitignored, ADR 0003).
# libetonyek-test: Keynote decks saved by Keynote 1 to 9, with libetonyek's own output
# (.raw, .fodp, .xhtml) next to each file. Licence: CC-BY-SA 4.0 (its README).
set -euo pipefail
cd "$(dirname "$0")/../.."
mkdir -p corpus
if [ ! -d corpus/libetonyek-test ]; then
  git clone --quiet --depth 1 https://git.libreoffice.org/libetonyek-test corpus/libetonyek-test
fi
git -C corpus/libetonyek-test log -1 --format='libetonyek-test at %H (%ci)'

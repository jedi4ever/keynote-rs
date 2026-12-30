#!/usr/bin/env python3
"""Count PostScript font names over decks: runs and characters per name, nothing else.

Runs `kn text --styles` on each deck and counts the `{FONT SIZEpt ...}` run headers. Prints
only font names with counts (safe for private decks: no text, no deck names).

Usage: font_census.py [--kn KN] DECK...   (or LABEL<TAB>DECK lines on stdin with `-`)
"""

import argparse
import collections
import re
import subprocess
import sys

RUN = re.compile(r"\{([^{}]*)\}([^{]*)")
SIZE = re.compile(r"^\d+(\.\d+)?pt$")
FLAGS = {"bold", "italic", "link"}


def decks(names):
    if names == ["-"]:
        for line in sys.stdin:
            if line.strip():
                yield line.rstrip("\n").split("\t")[-1]
    else:
        yield from names


def count(text, runs, chars, sizes):
    for line in text.splitlines():
        for header, body in RUN.findall(line):
            words = header.split()
            first = words[0] if words else ""
            font = "(none)" if not first or SIZE.match(first) or first in FLAGS or first[0] == "#" else first
            size = next((w for w in words if SIZE.match(w)), "(none)")
            runs[font] += 1
            chars[font] += len(body)
            sizes[size] += 1


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--kn", default="kn")
    parser.add_argument("--sizes", action="store_true", help="also count font sizes")
    parser.add_argument("decks", nargs="+")
    args = parser.parse_args()
    runs, chars, sizes = collections.Counter(), collections.Counter(), collections.Counter()
    failed = 0
    for deck in decks(args.decks):
        made = subprocess.run([args.kn, "text", "--styles", deck], capture_output=True, text=True, check=False)
        if made.returncode != 0:
            failed += 1
            continue
        count(made.stdout, runs, chars, sizes)
    for font, n in runs.most_common():
        print(f"{n}\t{chars[font]}\t{font}")
    if args.sizes:
        for size, n in sizes.most_common(30):
            print(f"size\t{n}\t{size}")
    print(f"failed decks: {failed}", file=sys.stderr)


if __name__ == "__main__":
    main()

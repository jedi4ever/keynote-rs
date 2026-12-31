"""The colour Keynote shows for application theme pictures that are not in a deck.

For every slide whose background names such a picture (`--theme-asset:'NAME'` in the page
`kn html` writes), take the median colour of the border of Keynote's own thumbnail of that
slide (the border is where the background shows). Prints per picture: slides, decks, the
median colour over those slides and how far the slides spread around it.
Names are Apple's theme picture names, not deck content.

Usage: asset_colours.py KN WORKDIR < deck paths
"""

import collections
import pathlib
import re
import shutil
import statistics
import subprocess
import sys

import stats
from PIL import Image

SECTION = re.compile(r'<section class="slide" style="([^"]*)"')
ASSET = re.compile(r"--theme-asset:(?:'|&#39;)([^'&]*)")


def border(image):
    """Median colour of the outer ring (3 % of the smaller side) of `image`."""
    image = stats.to_srgb(image).convert("RGB")
    w, h = image.size
    ring = max(2, round(min(w, h) * 0.03))
    pixels = image.load()
    edge = [pixels[x, y] for y in range(h) for x in range(w) if min(x, y, w - 1 - x, h - 1 - y) < ring]
    return tuple(round(statistics.median(p[i] for p in edge)) for i in range(3))


def main():
    kn, work = sys.argv[1], pathlib.Path(sys.argv[2])
    colours = collections.defaultdict(list)
    decks = collections.defaultdict(set)
    for number, deck in enumerate(line.rstrip("\n") for line in sys.stdin):
        out = work / "assets"
        shutil.rmtree(out, ignore_errors=True)
        command = [kn, "html", "--thumbnails", "-o", str(out), deck]
        made = subprocess.run(command, capture_output=True, check=False)
        if made.returncode != 0:
            continue
        page = (out / "index.html").read_text(encoding="utf-8", errors="replace")
        for slide, style in enumerate(SECTION.findall(page), start=1):
            asset = ASSET.search(style)
            thumbs = list((out / "thumbnails").glob(f"{slide}.*")) if asset else []
            if thumbs:
                name = asset.group(1).lower().rsplit("/", 1)[-1]
                colours[name].append(border(Image.open(thumbs[0])))
                decks[name].add(number)
    for name, seen in sorted(colours.items(), key=lambda kv: -len(kv[1])):
        mid = tuple(round(statistics.median(c[i] for c in seen)) for i in range(3))
        colour = f"#{mid[0]:02x}{mid[1]:02x}{mid[2]:02x}"
        spread = round(statistics.mean(max(abs(c[i] - mid[i]) for i in range(3)) for c in seen), 1)
        print(f"{name}\tslides {len(seen)}\tdecks {len(decks[name])}\t{colour}\tspread {spread}")


if __name__ == "__main__":
    main()

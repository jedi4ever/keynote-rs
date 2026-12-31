"""How far Keynote's reflections reach: for every picture drawn with a reflection
(`-webkit-box-reflect` in the page `kn html` writes), read Keynote's own thumbnail below the
picture and report where the reflection has faded (numbers only).

Per picture: its height in points, the stored opacity, and the distance below its bottom
edge at which the thumbnail is back to within 15 % and 50 % of the way to the background.
Usage: reflect_probe.py KN WORKDIR < deck paths
"""

import pathlib
import re
import shutil
import statistics
import subprocess
import sys

import stats
from PIL import Image

SECTION = re.compile(r'<section class="slide" style="[^"]*?width:([0-9.]+)px;height:([0-9.]+)px.*?</section>', re.S)
MEDIA = re.compile(
    r'<div class="media" style="left:(-?[0-9.]+)px;top:(-?[0-9.]+)px;width:([0-9.]+)px;height:([0-9.]+)px;'
    r"-webkit-box-reflect:[^\"]*rgba\(0,0,0,([0-9.]+)\)"
)


def fade(image, scale, frame, slide_h):
    """Distances (points) at which the reflection is 50 % and 15 % of its first row."""
    x, y, w, h = frame
    left, right = round((x + 0.2 * w) * scale), round((x + 0.8 * w) * scale)
    left, right = max(left, 2), min(right, image.width - 2)
    bottom = (y + h) * scale
    if right - left < 8 or bottom + 6 > min(image.height, slide_h * scale):
        return None
    pixels = image.load()
    background = pixels[1, image.height - 2]
    rows = []
    for row in range(int(bottom) + 1, image.height - 1):
        line = [pixels[c, row] for c in range(left, right)]
        rows.append(sum(sum(abs(p[i] - background[i]) for i in range(3)) for p in line) / len(line) / 3)
    if len(rows) < 4 or rows[0] < 6:
        return None
    reach = []
    for share in (0.5, 0.15):
        below = [i for i, value in enumerate(rows) if value <= rows[0] * share]
        reach.append(round((below[0] + 0.5) / scale) if below else None)
    return reach


def main():
    kn, work = sys.argv[1], pathlib.Path(sys.argv[2])
    found = []
    for deck in (line.rstrip("\n") for line in sys.stdin):
        out = work / "reflect"
        shutil.rmtree(out, ignore_errors=True)
        command = [kn, "html", "--thumbnails", "-o", str(out), deck]
        if subprocess.run(command, capture_output=True, check=False).returncode != 0:
            continue
        page = (out / "index.html").read_text(encoding="utf-8", errors="replace")
        for slide, section in enumerate(SECTION.finditer(page), start=1):
            width, height = float(section.group(1)), float(section.group(2))
            thumbs = list((out / "thumbnails").glob(f"{slide}.*"))
            for media in MEDIA.finditer(section.group(0)) if thumbs else []:
                image = stats.to_srgb(Image.open(thumbs[0])).convert("RGB")
                x, y, w, h, opacity = (float(v) for v in media.groups())
                reach = fade(image, image.width / width, (x, y, w, h), height)
                if reach:
                    found.append((round(h), opacity, reach[0], reach[1]))
    print(f"pictures {len(found)}")
    for h, opacity, half, end in sorted(set(found)):
        count = found.count((h, opacity, half, end))
        print(f"height {h}\topacity {opacity}\thalf at {half}\tgone at {end}\tx{count}")
    ends = [e / h for h, _, _, e in found if e]
    if ends:
        print(f"gone at / height: median {statistics.median(ends):.2f}, min {min(ends):.2f}, max {max(ends):.2f}")


if __name__ == "__main__":
    main()

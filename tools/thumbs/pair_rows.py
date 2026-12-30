"""Row profile of a pair image (ours | Keynote's): edge pixels per row band, 80 bands, as a
bar of digits 0-9 per side. Shows text lines and their pitch without any content.
Usage: pair_rows.py PAIR.png"""

import sys

from PIL import Image, ImageFilter

BANDS = 80
pair = Image.open(sys.argv[1])
half = (pair.width - 16) // 2
for who, box in (("ours", (0, 0, half, pair.height)), ("keynote", (pair.width - half, 0, pair.width, pair.height))):
    edges = pair.crop(box).convert("L").filter(ImageFilter.FIND_EDGES)
    w, h = edges.size
    px = edges.load()
    rows = [0] * BANDS
    for y in range(4, h - 4):
        rows[y * BANDS // h] += sum(1 for x in range(4, w - 4) if px[x, y] > 48)
    top = max(rows) or 1
    print(f"{who:8}", "".join(str(min(9, r * 10 // top)) for r in rows))

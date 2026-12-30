"""Numbers about one pair image (ours | Keynote's, from compare.py --pairs): where the ink sits
in each half, as percentages of the slide. No pixels leave the machine.
Usage: pair_boxes.py PAIR.png [PAIR.png ...]"""

import sys

from PIL import Image, ImageFilter


def rows_and_columns(image):
    """Shares of edge pixels per horizontal band (10) and per vertical band (10), in percent."""
    edges = image.convert("L").filter(ImageFilter.FIND_EDGES)
    w, h = edges.size
    data = edges.crop((3, 3, w - 3, h - 3))
    w, h = data.size
    pixels = data.load()
    rows, columns = [0] * 10, [0] * 10
    for y in range(h):
        for x in range(w):
            if pixels[x, y] > 48:
                rows[y * 10 // h] += 1
                columns[x * 10 // w] += 1
    total = max(1, sum(rows))
    return [round(100 * r / total) for r in rows], [round(100 * c / total) for c in columns], total


for name in sys.argv[1:]:
    pair = Image.open(name)
    half = (pair.width - 8) // 2
    ours, theirs = pair.crop((0, 0, half, pair.height)), pair.crop((pair.width - half, 0, pair.width, pair.height))
    for who, image in (("ours", ours), ("keynote", theirs)):
        rows, columns, total = rows_and_columns(image)
        print(f"{who:8} ink {total:6}  top-to-bottom {rows}  left-to-right {columns}")

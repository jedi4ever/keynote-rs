"""Where the top third of our slide (titles) sits relative to Keynote's thumbnail: numbers only.

For a slide pair (ours already resized to the thumbnail): the edges ("ink") in the top third
of each, their bounding boxes, and the shift that best lines the two up. A constant shift
means placement; equal left/top with a different right/bottom means size or wrapping.
"""

import collections

from PIL import ImageFilter

REACH = 14  # shifts tried, in thumbnail pixels


def ink(image):
    """Edge pixels of the top third as rows of 0/1 (a 2 px rim is left out)."""
    w, h = image.width, image.height // 3
    edges = image.convert("L").filter(ImageFilter.FIND_EDGES).crop((2, 2, w - 2, h))
    data = list(edges.getdata())
    w -= 4
    return [[1 if v > 48 else 0 for v in data[r * w : (r + 1) * w]] for r in range(len(data) // w)]


def box(rows):
    """Left, top, right, bottom of the ink, or None."""
    ys = [y for y, row in enumerate(rows) if any(row)]
    if not ys:
        return None
    cols = [x for x in range(len(rows[0])) if any(row[x] for row in rows)]
    return cols[0], ys[0], cols[-1], ys[-1]


def best_shift(a, b):
    """The d minimising the mismatch of profile a[i] against b[i + d]."""
    best = (None, 0)
    for d in range(-REACH, REACH + 1):
        pairs = [(a[i], b[i + d]) for i in range(len(a)) if 0 <= i + d < len(b)]
        cost = sum(abs(x - y) for x, y in pairs) / max(1, len(pairs))
        if best[0] is None or cost < best[0]:
            best = (cost, d)
    return best[1]


def measure(ours, theirs):
    """Shift and box differences (ours minus Keynote's) in thumbnail pixels, or None."""
    a, b = ink(theirs), ink(ours)
    box_a, box_b = box(a), box(b)
    if not box_a or not box_b or sum(map(sum, a)) < 40 or sum(map(sum, b)) < 40:
        return None
    rows_a, rows_b = [sum(r) for r in a], [sum(r) for r in b]
    cols_a = [sum(r[x] for r in a) for x in range(len(a[0]))]
    cols_b = [sum(r[x] for r in b) for x in range(len(b[0]))]
    return {
        "dy": best_shift(rows_a, rows_b),
        "dx": best_shift(cols_a, cols_b),
        "edges": [q - p for p, q in zip(box_a, box_b, strict=True)],
        "ink": sum(map(sum, b)) / sum(map(sum, a)),
        "scale": 200 / theirs.height,
    }


def summary(rows):
    """Histograms of the measures, normalised to a 200 px high thumbnail."""
    rows = [r for r in rows if r]
    if not rows:
        return "no titles measured"

    def hist(values):
        c = collections.Counter(round(v) for v in values)
        return " ".join(f"{k:+d}:{c[k]}" for k in sorted(c))

    out = [f"slides with ink {len(rows)}"]
    out.append("dy (down +) " + hist(r["dy"] * r["scale"] for r in rows))
    out.append("dx (right +) " + hist(r["dx"] * r["scale"] for r in rows))
    for i, name in enumerate(("left", "top", "right", "bottom")):
        out.append(f"{name} edge " + hist(max(-20, min(20, r["edges"][i] * r["scale"])) for r in rows))
    ratios = sorted(r["ink"] for r in rows)
    out.append(
        f"ink ratio ours/keynote median {ratios[len(ratios) // 2]:.2f}, p10 {ratios[len(ratios) // 10]:.2f}, "
        f"p90 {ratios[len(ratios) * 9 // 10]:.2f}"
    )
    return "\n".join(out)

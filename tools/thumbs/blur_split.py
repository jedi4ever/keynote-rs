"""Split the slides of a comparison report by plain score and blurred score (counts only).

Rows: close, partial, different (plain score). Columns: the blurred score, in bands. A slide
with a high plain score and a low blurred one differs at the edges only (anti-aliasing, a
pixel of shift, JPEG softness); a high blurred score is a real difference.

Usage: blur_split.py REPORT.json [WORST]   (WORST: list that many slides by blurred score)
"""

import json
import sys

BANDS = (0.5, 1.0, 1.5, 2.0, 3.0, 5.0)
ROWS = (("close", 0.0, 3.0), ("partial", 3.0, 8.0), ("different", 8.0, 1e9))


def main():
    with open(sys.argv[1], encoding="utf-8") as handle:
        report = json.load(handle)
    slides = []
    for label, deck in report.items():
        soft = deck.get("blurred", {})
        slides += [
            (score, soft[number], label, number) for number, score in deck.get("slides", {}).items() if number in soft
        ]
    heads = [f"<={b}" for b in BANDS] + [f">{BANDS[-1]}"]
    print("plain \\ blurred\t" + "\t".join(heads) + "\ttotal")
    for name, low, high in ROWS:
        row = [s for s in slides if low < s[0] <= high or (low == 0.0 and s[0] == 0.0)]
        counts = [0] * (len(BANDS) + 1)
        for _, soft, _, _ in row:
            counts[next((i for i, b in enumerate(BANDS) if soft <= b), len(BANDS))] += 1
        print(name + "\t" + "\t".join(str(c) for c in counts) + f"\t{len(row)}")
    worst = int(sys.argv[2]) if len(sys.argv) > 2 else 0
    for score, soft, label, number in sorted(slides, key=lambda s: -s[1])[:worst]:
        print(f"{label} slide {number}: blurred {soft}, plain {score}")


if __name__ == "__main__":
    main()

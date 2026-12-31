"""How far our render sits from Keynote's thumbnail, per slide (numbers only).

For each slide: our printed page (48 dpi) against the thumbnail scaled up to the same size;
the horizontal and the vertical shift (in slide points, positive = ours is right of / below
Keynote's) that gives the smallest difference, searched separately, and how much the
difference drops at that shift. Slides where no shift helps are 0 0.

Usage: shift_probe.py KN DECK WORKDIR [ANAGLYPH_DIR SLIDE,SLIDE...]
With ANAGLYPH_DIR, writes for the named slides an overlay (ours red, Keynote's cyan).
"""

import argparse
import collections
import pathlib
import shutil
import subprocess
import sys

import printing
import stats
from PIL import Image, ImageChops, ImageStat

REACH = 10  # pixels at 48 dpi each way (15 points)


def difference(ours, theirs, dx, dy):
    """Mean absolute difference of the overlap when `ours` is moved by (-dx, -dy)."""
    w, h = ours.size
    box_o = (max(dx, 0) + REACH, max(dy, 0) + REACH, w + min(dx, 0) - REACH, h + min(dy, 0) - REACH)
    box_t = (box_o[0] - dx, box_o[1] - dy, box_o[2] - dx, box_o[3] - dy)
    diff = ImageChops.difference(ours.crop(box_o), theirs.crop(box_t))
    return ImageStat.Stat(diff).mean[0]


def best(ours, theirs, axis):
    scores = {}
    for step in range(-REACH, REACH + 1):
        scores[step] = difference(ours, theirs, step if axis == "x" else 0, step if axis == "y" else 0)
    shift = min(scores, key=scores.get)
    return shift, scores[0], scores[shift]


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("kn")
    parser.add_argument("deck")
    parser.add_argument("work")
    parser.add_argument("anaglyphs", nargs="?")
    parser.add_argument("slides", nargs="?", default="")
    args = parser.parse_args()
    args.chrome, args.count = "google-chrome", 0
    work = pathlib.Path(args.work)
    out = work / "html"
    shutil.rmtree(out, ignore_errors=True)
    made = subprocess.run(
        [args.kn, "html", "--print", "--thumbnails", "-o", str(out), args.deck],
        capture_output=True,
        text=True,
        check=True,
    )
    count = int(made.stdout.split(": ", 1)[1].split()[0])
    thumbs = {int(p.stem): p for p in (out / "thumbnails").glob("*.*")}
    wanted = {int(s) for s in args.slides.split(",") if s}
    xs, ys = collections.Counter(), collections.Counter()
    for first in range(1, count + 1, printing.BATCH):
        last = min(first + printing.BATCH - 1, count)
        batch = work / "batch"
        shutil.rmtree(batch, ignore_errors=True)
        subprocess.run(
            [args.kn, "html", "--print", "--slides", f"{first}-{last}", "-o", str(batch), args.deck],
            capture_output=True,
            check=True,
        )
        pages = printing.print_pdf(batch / "print.html", args, work) or []
        for number, page in enumerate(pages, first):
            if number not in thumbs:
                continue
            ours = page.convert("L")
            theirs = stats.to_srgb(Image.open(thumbs[number])).convert("L").resize(ours.size, Image.Resampling.BICUBIC)
            points = 72 / 48
            dx, at0, atx = best(ours, theirs, "x")
            dy, _, aty = best(ours, theirs, "y")
            # A shift only counts when it lowers the difference by a tenth or more.
            dx = dx if atx < at0 * 0.9 else 0
            dy = dy if aty < at0 * 0.9 else 0
            xs[dx * points] += 1
            ys[dy * points] += 1
            if dx or dy:
                print(f"moved {number} {dx * points:+.1f} {dy * points:+.1f} {at0:.1f} {atx:.1f} {aty:.1f}")
            if number in wanted and args.anaglyphs:
                red = ours
                overlay = Image.merge("RGB", (red, theirs, theirs))
                overlay.save(pathlib.Path(args.anaglyphs) / f"shift-{number}.png")
                print(
                    f"slide {number}: dx {dx * points:+.1f} pt, dy {dy * points:+.1f} pt"
                    f", difference {at0:.1f} -> x {atx:.1f} / y {aty:.1f}"
                )
    for name, counts in (("horizontal", xs), ("vertical", ys)):
        total = sum(counts.values())
        print(name, "shift in points: slides", total, " ".join(f"{k:+.1f}:{v}" for k, v in sorted(counts.items())))


if __name__ == "__main__":
    sys.exit(main())

#!/usr/bin/env python3
"""Score `kn pptx` against Keynote's own thumbnails, as the HTML renderer is scored.

For each deck: `kn html --thumbnails` extracts Keynote's thumbnails, `kn pptx` converts the
deck (skipped slides stay in, hidden, so slide numbers match), tools/pptx/render.sh draws
every slide with ONLYOFFICE, and each slide is scored against its thumbnail with the same
score, blurred score and thresholds as tools/thumbs/compare.py (close <= 3 %, different
> 8 %). ONLYOFFICE is not PowerPoint: the number says how the file renders there.

Usage: compare.py [--kn KN] [--work DIR] [--pairs DIR] [--report FILE] DECK...
       (or LABEL<TAB>DECK lines on stdin with `-`)
"""

import argparse
import json
import pathlib
import shutil
import subprocess
import sys
import tempfile

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "thumbs"))

import stats  # noqa: E402  (tools/thumbs, put on the path above)
from compare import CLOSE, PARTIAL, score  # noqa: E402
from PIL import Image  # noqa: E402

WIDTH = 1024


def run(command):
    return subprocess.run(command, capture_output=True, encoding="utf-8", check=False)


def render(deck, args, work):
    """Keynote's thumbnails by slide number and ONLYOFFICE's pages, or an error."""
    html, pptx, pages = work / "html", work / "deck.pptx", work / "pages"
    for old in (html, pages):
        shutil.rmtree(old, ignore_errors=True)
    if run([args.kn, "html", "--thumbnails", "-o", str(html), deck]).returncode != 0:
        return None, "kn html failed"
    thumbs = {int(p.stem): p for p in (html / "thumbnails").glob("*.*") if p.stem.isdigit()}
    if not thumbs:
        return None, "no thumbnails"
    converted = run([args.kn, "pptx", "-o", str(pptx), deck])
    if converted.returncode != 0:
        return None, "kn pptx failed"
    drawn = run([str(HERE / "render.sh"), str(pptx), str(pages), str(WIDTH), "--png-only"])
    if drawn.returncode != 0:
        return None, f"ONLYOFFICE failed ({drawn.returncode})"
    count = int(converted.stdout.rsplit(": ", 1)[-1].split()[0])
    rendered = sorted(pages.glob("slide-*.png"), key=lambda p: int(p.stem.split("-")[1]))
    if len(rendered) != count:
        return None, f"{len(rendered)} pages for {count} slides"
    return (thumbs, rendered), None


def compare_deck(deck, args, work):
    found, error = render(deck, args, work)
    if error:
        return {"error": error}
    thumbs, rendered = found
    slides, soft = {}, {}
    for number, path in sorted(thumbs.items()):
        if number > len(rendered):
            continue
        try:
            theirs = stats.to_srgb(Image.open(path))
        except OSError:
            continue
        page = Image.open(rendered[number - 1])
        flat = Image.new("RGB", page.size, "white")
        flat.paste(page, mask=page.getchannel("A") if page.mode == "RGBA" else None)
        value, ours = score(flat, theirs)
        slides[number] = round(value, 2)
        soft[number] = round(stats.blurred(ours, theirs), 2)
        if args.pairs:
            pair = Image.new("RGB", (theirs.width * 2 + 4, theirs.height), "red")
            pair.paste(ours, (0, 0))
            pair.paste(theirs, (theirs.width + 4, 0))
            label = "".join(c if c.isalnum() or c in "-." else "_" for c in args.label_now)
            pair.resize((pair.width * 4, pair.height * 4)).save(pathlib.Path(args.pairs) / f"{label}-{number}.png")
    return {"pages": len(rendered), "thumbnails": len(thumbs), "slides": slides, "blurred": soft}


def summary(results):
    every = [v for r in results.values() for v in r.get("slides", {}).values()]
    if every:
        close = sum(v <= CLOSE for v in every)
        partial = sum(CLOSE < v <= PARTIAL for v in every)
        print(
            f"ALL\tslides {len(every)}\tclose (<= {CLOSE}%) {close}\tpartial {partial}\t"
            f"different (> {PARTIAL}%) {len(every) - close - partial}"
        )
    soft = sorted(v for r in results.values() for v in r.get("blurred", {}).values())
    if soft:
        steps = (0.5, 1, 1.5, 2, 3, 5)
        print("BLURRED\tslides at or under " + ", ".join(f"{s}%: {sum(v <= s for v in soft)}" for s in steps))
    errors = [label for label, r in results.items() if "error" in r]
    print(f"ERRORS\t{len(errors)} decks not scored")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--kn", default="target/release/kn")
    parser.add_argument("--work", default=None)
    parser.add_argument("--pairs", default=None)
    parser.add_argument("--report", default=None)
    parser.add_argument("decks", nargs="+")
    args = parser.parse_args()
    if args.decks == ["-"]:
        items = [line.rstrip("\n").split("\t", 1) for line in sys.stdin if "\t" in line]
    else:
        items = [(d, d) for d in args.decks]
    if args.pairs:
        pathlib.Path(args.pairs).mkdir(parents=True, exist_ok=True)
    work = pathlib.Path(args.work or tempfile.mkdtemp(prefix="pptx-compare-"))
    work.mkdir(parents=True, exist_ok=True)
    results = {}
    for label, deck in items:
        args.label_now = label
        result = compare_deck(deck, args, work)
        results[label] = result
        if "error" in result:
            print(f"{label}\t{result['error']}", flush=True)
            continue
        values = list(result["slides"].values())
        mean = sum(values) / len(values) if values else 0
        close = sum(v <= CLOSE for v in values)
        print(f"{label}\tslides {len(values)}\tmean {mean:.1f}%\tclose {close}/{len(values)}", flush=True)
    summary(results)
    if args.report:
        text = json.dumps(results, indent=1, sort_keys=True)
        pathlib.Path(args.report).write_text(text, encoding="utf-8", newline="\n")
    if not args.work:
        shutil.rmtree(work, ignore_errors=True)


if __name__ == "__main__":
    main()

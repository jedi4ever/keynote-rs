"""Triage of thumbnail scores by what is on each slide: counts only.

Usage: triage.py KN REPORT.json WORKDIR < "label<TAB>deck path" lines
For every deck in the report: renders the page once, notes which features each slide has
(movie, table, rotated text, ...), and prints per feature how many slides with it are close
(<= 3 %), partial and different (> 8 %), with the share that is different. A feature whose
"different" share is far above the overall share points at a cause. With a FEATURE name as
fourth argument it also lists the different slides that have it, with their other
features. No text, names or pictures are printed.
"""

import collections
import json
import os
import pathlib
import re
import subprocess
import sys
import tempfile

import triage_lists

# KN_TRIAGE=blurred ranks by the blurred score (edge noise cancelled): close <= 1, bad > 2.
BLURRED = os.environ.get("KN_TRIAGE") == "blurred"
KEY = "blurred" if BLURRED else "slides"
CLOSE, PARTIAL = (1.0, 2.0) if BLURRED else (3.0, 8.0)
EMOJI = re.compile("[\U0001f300-\U0001faff\u2600-\u27bf]")
TAG = re.compile(r"<[^>]+>")


TEXT_STYLES = {
    "letter spacing": r"letter-spacing:",
    "strike-through": r"line-through",
    "underline": r"text-decoration-line:[^;\"]*underline",
    "outlined text": r"-webkit-text-stroke",
    "super or subscript": r"vertical-align:",
    "capitals": r"text-transform:|font-variant-caps",
    "text shadow": r"text-shadow:",
    "text highlight": r"<span[^>]*background-color:",
    "paragraph indent": r"text-indent:",
    "tab": r'class="tab',
}


def text_features(section, text):
    """How much text a slide has and how it is set (names only, no text)."""
    boxes = section.count('class="box')
    tests = {
        "one text box": boxes == 1,
        "more than 3 text boxes": boxes > 3,
        "150 to 600 characters": 150 < len(text) <= 600,
        "more than 600 characters": len(text) > 600,
        "centred text": "text-align:center" in section,
        "bold or medium text": "font-weight:700" in section or "font-weight:500" in section,
    }
    styled = {name for name, pattern in TEXT_STYLES.items() if re.search(pattern, section)}
    return {name for name, holds in tests.items() if holds} | styled


def features(section):
    """The feature names of one `<section class="slide">`."""
    found = set()

    def has(name, pattern):
        if re.search(pattern, section):
            found.add(name)

    has("movie", r"<video")
    has("picture", r'<div class="media[^>]*><img')
    has("tiff picture", r'src="[^"]*\.tiff?"')
    has("table", r'<table class="kn')
    has("chart", r'class="chart')
    has("shape", r'class="shape"')
    has("auto-size text", r'class="box[^"]* auto')
    has("shrink-to-fit text", r"data-shrink")
    has("rotated object", r"rotate\(")
    has("cropped picture", r'<(img|video)[^>]*style="left:-[0-9.]*[1-9]')
    has("object over the edge", r'class="(media|shape|box[^"]*)"[^>]*style="left:-')
    has("bullets", r'class="label"')
    has("picture fill", r"background-image|<pattern|<image")
    has("shadow", r"drop-shadow")
    has("opacity", r"opacity:0")
    has("builds", r"data-layer")
    has("gradient", r"gradient")
    has("line ends", r"<marker|line-end")
    has("background picture not in the file", r'<section class="slide" style="[^"]*background:#a8a8a8')
    has("pdf picture", r'src="[^"]*\.pdf"')
    has("instant alpha", r"clip-path:path\(evenodd")
    has("link", r"<a ")
    # A box that grows with its text (stored height 0) whose fill or stroke is a flat line.
    has("filled box of height 0", r"(?:path\('|d=\")M[0-9.]+ ([0-9.]+)L[0-9.]+ \1L[0-9.]+ \1L[0-9.]+ \1Z")
    has("serif font", r"font-family:[^;]*,serif;")
    has("monospace font", r"font-family:[^;]*,monospace;")
    shapes = len(re.findall(r'class="shape"', section))
    if shapes > 10:
        found.add("more than 10 shapes")
    pictures = len(re.findall(r'<div class="media', section))
    if pictures > 3:
        found.add("more than 3 pictures or movies")
    if 'class="box' not in section:
        found.add("no text")
    text = TAG.sub("", section)
    if EMOJI.search(text):
        found.add("emoji")
    found |= text_features(section, text)
    found |= triage_lists.list_features(section)
    for family in set(re.findall(r"font-family:'?([^,;'\"]+)", section)):
        if not family.startswith("Helvetica"):
            found.add("other font")
    sizes = [float(s) for s in re.findall(r"font-size:([0-9.]+)px", section)]
    if sizes and min(sizes) < 16:
        found.add("text under 16 pt")
    return found or {"nothing special"}


def band(score):
    return 0 if score <= CLOSE else 1 if score <= PARTIAL else 2


def main(kn, report, work, only=None):
    scores = json.loads(pathlib.Path(report).read_text())
    table = collections.defaultdict(lambda: [0, 0, 0])
    total = [0, 0, 0]
    per_deck = []
    for line in sys.stdin:
        label, deck = line.rstrip("\n").split("\t")
        slides = scores.get(label, {}).get(KEY, {})
        if not slides:
            continue
        with tempfile.TemporaryDirectory(dir=work) as out:
            done = subprocess.run([kn, "html", "-o", out, deck], capture_output=True, check=False)
            if done.returncode:
                print(f"{label}: not rendered: {done.stderr.decode(errors='replace')[-120:]!r}", file=sys.stderr)
                continue
            html = pathlib.Path(out, "index.html").read_text()
        bad = 0
        for match in re.finditer(r'<div class="frame[^"]*" id="s(\d+)".*?</section>', html, re.S):
            score = slides.get(match.group(1))
            if score is None:
                continue
            b = band(score)
            total[b] += 1
            bad += b == 2
            hidden = {"hidden slide"} if "frame skipped" in match.group(0)[:60] else set()
            found = triage_lists.generation_features(kn, deck, features(match.group(0)) | hidden)
            if b == 2 and only in found:
                print(f"{label} slide {match.group(1)} {score:.1f}: {', '.join(sorted(found - {only}))}")
            for name in found:
                table[name][b] += 1
        per_deck.append((bad, len(slides), label))
    share = total[2] / max(1, sum(total))
    print(f"slides {sum(total)}: close {total[0]}, partial {total[1]}, different {total[2]} ({share:.1%})")
    print("feature\tslides\tclose\tpartial\tdifferent\tdifferent share\tlift")
    rows = sorted(table.items(), key=lambda kv: -kv[1][2])
    for name, (close, partial, different) in rows:
        n = close + partial + different
        lift = different / n / max(share, 1e-9)
        print(f"{name}\t{n}\t{close}\t{partial}\t{different}\t{different / n:.1%}\t{lift:.1f}x")
    print("decks with the most different slides (label: different of slides)")
    for bad, n, label in sorted(per_deck, reverse=True)[:12]:
        print(f"{label}: {bad} of {n}")


if __name__ == "__main__":
    main(*sys.argv[1:5])

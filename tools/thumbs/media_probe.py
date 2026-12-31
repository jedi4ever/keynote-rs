"""Poster and PDF probes on one deck (numbers only).
Usage: media_probe.py KN DECK SLIDE WORKDIR
Prints, for each stored file of the slide: kind, type, bytes, pixel size and mean colour
(pictures), and for the slide's image objects (type 3005) the top-level field numbers."""

import pathlib
import re
import subprocess
import sys
import tempfile

from PIL import Image, ImageStat

kn, deck, slide, work = sys.argv[1:5]
with tempfile.TemporaryDirectory(dir=work) as out:
    listing = subprocess.run([kn, "media", "--slides", slide, deck], capture_output=True, text=True, check=False).stdout
    subprocess.run([kn, "html", "--slides", slide, "-o", out, deck], capture_output=True, check=False)
    page = pathlib.Path(out, "index.html").read_text()
    for line in listing.splitlines():
        print("\t".join(line.split("\t")[:4]))
    for name in sorted(set(re.findall(r'(?:src|poster)="(media/[^"]+)"', page))):
        path = pathlib.Path(out, name)
        role = "poster" if f'poster="{name}"' in page else "src"
        try:
            raw = Image.open(path)
            alpha = round(ImageStat.Stat(raw.convert("RGBA").getchannel("A")).mean[0])
            image = raw.convert("RGB")
            mean = [round(v) for v in ImageStat.Stat(image).mean]
            print(role, path.suffix, path.stat().st_size, image.size, raw.mode, "mean", mean, "alpha mean", alpha)
        except OSError:
            print(role, path.suffix, path.stat().st_size if path.exists() else "missing")
    thumb = next(iter(pathlib.Path(out).glob("thumbnails/*")), None)
dump = subprocess.run(
    [kn, "dump", "--fields", "--type", "3005", deck], capture_output=True, text=True, check=False
).stdout
shapes = {}
for block in re.split(r"^(?=#)", dump, flags=re.M):
    fields = tuple(re.findall(r"^  (\d+)[ :]", block, re.M))
    if fields:
        shapes[fields] = shapes.get(fields, 0) + 1
for fields, count in sorted(shapes.items(), key=lambda kv: -kv[1])[:8]:
    print(count, "image objects with fields", " ".join(fields))

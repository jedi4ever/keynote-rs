"""For each printed page, the thumbnail it matches best (index offsets only, no pictures kept).
Usage: page_offsets.py KN DECK WORKDIR"""

import collections
import pathlib
import subprocess
import sys
import tempfile

import pymupdf
import stats
from PIL import Image, ImageChops, ImageStat

kn, deck, work = sys.argv[1:4]
with tempfile.TemporaryDirectory(dir=work) as out:
    subprocess.run([kn, "html", "--print", "--thumbnails", "-o", out, deck], capture_output=True, check=True)
    pdf = pathlib.Path(out, "a.pdf")
    subprocess.run(
        [
            "google-chrome",
            "--headless=new",
            "--no-sandbox",
            "--disable-gpu",
            "--no-pdf-header-footer",
            f"--user-data-dir={out}/prof",
            "--virtual-time-budget=20000",
            f"--print-to-pdf={pdf}",
            pathlib.Path(out, "print.html").as_uri(),
        ],
        capture_output=True,
        check=False,
        timeout=400,
    )
    thumbs = {int(p.stem): stats.to_srgb(Image.open(p)) for p in pathlib.Path(out, "thumbnails").glob("*")}
    small = {n: t.resize((64, 36)) for n, t in thumbs.items()}
    doc = pymupdf.open(pdf)
    offsets = collections.Counter()
    for i, page in enumerate(doc, 1):
        pix = page.get_pixmap(dpi=8)
        ours = Image.frombytes("RGB", (pix.width, pix.height), pix.samples).resize((64, 36))
        diff = {n: sum(ImageStat.Stat(ImageChops.difference(ours, t)).mean) for n, t in small.items()}
        offsets[min(diff, key=diff.get) - i] += 1
    print("pages", len(doc), "thumbnails", len(thumbs), "best-match offsets", offsets.most_common(6))
    print("thumbnail numbers", sorted(thumbs)[:5], "...", sorted(thumbs)[-3:])

"""Coarse per-cell mean brightness (4 x 4 grid) of our printed page vs Keynote's thumbnail for
some slides: numbers only. Usage: cell_diff.py KN DECK SLIDES WORKDIR"""

import pathlib
import subprocess
import sys
import tempfile

import pymupdf
import stats
from PIL import Image, ImageStat

kn, deck, slides, work = sys.argv[1:5]
with tempfile.TemporaryDirectory(dir=work) as out:
    subprocess.run(
        [kn, "html", "--print", "--thumbnails", "--slides", slides, "-o", out, deck], capture_output=True, check=True
    )
    pdf = pathlib.Path(out, "a.pdf")
    subprocess.run(
        [
            "google-chrome",
            "--headless=new",
            "--no-sandbox",
            "--disable-gpu",
            "--no-pdf-header-footer",
            f"--user-data-dir={out}/prof",
            "--virtual-time-budget=10000",
            f"--print-to-pdf={pdf}",
            pathlib.Path(out, "print.html").as_uri(),
        ],
        capture_output=True,
        check=False,
        timeout=300,
    )
    doc = pymupdf.open(pdf)
    thumbs = sorted(pathlib.Path(out, "thumbnails").glob("*"), key=lambda p: int(p.stem))
    for page, thumb in zip(doc, thumbs, strict=False):
        theirs = stats.to_srgb(Image.open(thumb)).convert("L")
        pix = page.get_pixmap(dpi=20)
        ours = Image.frombytes("RGB", (pix.width, pix.height), pix.samples).convert("L").resize(theirs.size)

        def grid(im):
            w, h = im.size
            return [
                [
                    round(ImageStat.Stat(im.crop((c * w // 4, r * h // 4, (c + 1) * w // 4, (r + 1) * h // 4))).mean[0])
                    for c in range(4)
                ]
                for r in range(4)
            ]

        print("slide", thumb.stem)
        for a, b in zip(grid(ours), grid(theirs), strict=True):
            print("  ours", a, " keynote", b)

"""Printing a page to PDF with headless Chrome and rasterising the pages."""

import os
import pathlib
import shutil
import subprocess

from PIL import Image

try:
    import pymupdf
except ImportError:  # pdftoppm instead
    pymupdf = None

BATCH = 15


def print_pdf(page, args, work):
    """Rasterised pages of `page` printed by headless Chrome, or None."""
    args.count += 1
    pdf = work / f"deck-{args.count}.pdf"
    profile = work / f"chrome-{args.count}"
    chrome = [
        args.chrome,
        "--headless=new",
        "--no-sandbox",
        "--disable-gpu",
        "--no-pdf-header-footer",
        f"--user-data-dir={profile}",
        "--virtual-time-budget=10000",
        f"--print-to-pdf={pdf}",
        page.as_uri(),
    ]
    # Chrome's own temp folders go inside the profile folder, which is removed below.
    profile.mkdir(parents=True, exist_ok=True)
    env = {**os.environ, "TMPDIR": str(profile)}
    subprocess.run(chrome, capture_output=True, timeout=300, check=False, env=env)
    shutil.rmtree(profile, ignore_errors=True)
    if not pdf.exists():
        return None
    pages = rasterise(str(pdf), None)
    pdf.unlink()
    return pages


def rasterise(pdf, sizes):
    """Page images of `pdf`, each at the given (width, height)."""
    pages = []
    if pymupdf:
        with pymupdf.open(pdf) as doc:
            for page in doc:
                pix = page.get_pixmap(dpi=48)
                pages.append(Image.frombytes("RGB", (pix.width, pix.height), pix.samples))
    else:
        out = pathlib.Path(pdf).with_suffix("")
        subprocess.run(["pdftoppm", "-r", "48", "-png", pdf, str(out)], check=True)
        pages = [
            Image.open(p).convert("RGB")
            for p in sorted(out.parent.glob(out.name + "-*.png"), key=lambda p: int(p.stem.rsplit("-", 1)[1]))
        ]
    return pages

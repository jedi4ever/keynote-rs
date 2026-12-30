"""How much of each printed page the slide covers (numbers only): prints the page size and,
per page, the right and bottom edge of the non-white area as a share of the page.
Usage: print_scale.py KN DECK SLIDES WORKDIR [EXTRA_CSS]"""

import pathlib
import subprocess
import sys
import tempfile

import pymupdf
from PIL import Image, ImageChops

kn, deck, slides, work = sys.argv[1:5]
extra = sys.argv[5] if len(sys.argv) > 5 else ""
with tempfile.TemporaryDirectory(dir=work) as out:
    subprocess.run([kn, "html", "--print", "--slides", slides, "-o", out, deck], capture_output=True, check=True)
    page = pathlib.Path(out, "print.html")
    if extra:
        page.write_text(page.read_text().replace("</style>", extra + "</style>", 1))
    pdf = pathlib.Path(out, "deck.pdf")
    chrome = ["google-chrome", "--headless=new", "--no-sandbox", "--disable-gpu", "--no-pdf-header-footer"]
    chrome += [f"--user-data-dir={out}/profile", "--virtual-time-budget=10000", f"--print-to-pdf={pdf}", page.as_uri()]
    subprocess.run(chrome, capture_output=True, timeout=300, check=False)
    with pymupdf.open(pdf) as doc:
        print("pages", len(doc), "page size", [round(v) for v in doc[0].rect[2:]])
        shares = []
        for p in doc:
            pix = p.get_pixmap(dpi=24)
            image = Image.frombytes("RGB", (pix.width, pix.height), pix.samples)
            box = ImageChops.difference(image, Image.new("RGB", image.size, "white")).getbbox()
            shares.append("-" if not box else f"{box[2] / image.width:.2f}x{box[3] / image.height:.2f}")
        print(" ".join(shares))

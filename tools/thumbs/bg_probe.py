"""Stored slide background colours vs the thumbnail's top-left corner pixel (colours only)."""

import pathlib
import re
import subprocess
import sys
import tempfile

from PIL import Image

kn, deck, slides = sys.argv[1], sys.argv[2], [int(s) for s in sys.argv[3].split(",")]
with tempfile.TemporaryDirectory(dir=sys.argv[4] if len(sys.argv) > 4 else None) as out:
    subprocess.run([kn, "html", "--thumbnails", "-o", out, deck], capture_output=True, check=True)
    html = pathlib.Path(out, "index.html").read_text()
    frames = re.findall(r'<section class="slide" style="[^"]*?(background:[^;"]*)', html)
    for n in slides:
        thumbs = list(pathlib.Path(out, "thumbnails").glob(f"{n}.*"))
        corner = Image.open(thumbs[0]).convert("RGB").getpixel((2, 2)) if thumbs else None
        print(f"slide {n}: stored {frames[n - 1] if n <= len(frames) else None} | thumbnail corner {corner}")

"""Layout values of one rendered slide, without any text: box styles, label styles, shape
strokes. Usage: slide_probe.py KN DECK SLIDE_NUMBER WORKDIR"""

import pathlib
import re
import subprocess
import sys
import tempfile

kn, deck, number, work = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4]
with tempfile.TemporaryDirectory(dir=work) as out:
    subprocess.run([kn, "html", "--slides", number, "-o", out, deck], capture_output=True, check=True)
    html = pathlib.Path(out, "index.html").read_text()
start = html.find('<section class="slide"')
html = html[start : html.find("</section>", start)]
for m in re.finditer(r'<div class="(box[^"]*)"([^>]*)>', html):
    print("box", m.group(1), re.sub(r"\s+", " ", m.group(2))[:220])
for m in re.finditer(r'<p style="([^"]*)"><span class="label" style="([^"]*)"', html):
    print("label p:", m.group(1)[:120], "| span:", m.group(2)[:160])
for m in re.finditer(r'<path d="[^"]*" ([^/]*)/>', html):
    print("stroke", m.group(1)[:160])
for m in re.finditer(r'<div class="shape" style="([^"]*)"', html):
    print("shape", m.group(1)[:120])

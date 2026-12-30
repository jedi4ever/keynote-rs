"""Geometry of every drawable in the slide file that contains MARKER text: type, frame,
geometry flags and angle, and the shape path kind/size. Numbers only.
Usage: slide_geometry.py KN DECK MARKER"""

import re
import subprocess
import sys

t = subprocess.run([sys.argv[1], "dump", "--fields", sys.argv[2]], capture_output=True, text=True, check=True).stdout
blocks = re.findall(r"^#\d+ type \d+ .*?(?=^#|\Z)", t, re.S | re.M)
files = {re.search(r" in (\S+)", b).group(1) for b in blocks if sys.argv[3] in b}
num = r"fixed32 \d+ \(([-\d.e]+)\)"
geo = re.compile(
    r"1 \{\s*1 \{\s*1: "
    + num
    + r"\s*2: "
    + num
    + r"\s*\}\s*2 \{\s*1: "
    + num
    + r"\s*2: "
    + num
    + r"\s*\}\s*3: (\d+)(?:\s*4: "
    + num
    + ")?"
)
for b in blocks:
    head = b.split("\n")[0]
    if not any(f" in {f} " in head for f in files):
        continue
    kind = re.search(r" type (\d+) ", head).group(1)
    if kind not in ("2011", "3008", "3005", "2014", "5021"):
        continue
    m = geo.search(b)
    g = [round(float(v)) if v else None for v in m.groups()] if m else None
    src = re.search(r"^    3 \{\n      (\d+) \{", b, re.M)
    size = re.search(r"^      \d+ \{\n(?:        [^\n]*\n)*?        2 \{\s*1: " + num + r"\s*2: " + num, b, re.M)
    print(
        head.split(" in ")[0],
        "geom",
        g,
        "path",
        src.group(1) if src else None,
        "natural",
        [round(float(v)) for v in size.groups()] if size else None,
    )

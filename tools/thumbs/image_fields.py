"""Image (3005) and movie (3007) objects in the slide file containing MARKER: their top-level
fields with numbers only (strings replaced by their length). Usage: image_fields.py KN DECK MARKER"""

import re
import subprocess
import sys

t = subprocess.run([sys.argv[1], "dump", "--fields", sys.argv[2]], capture_output=True, text=True, check=True).stdout
blocks = re.findall(r"^#\d+ type \d+ .*?(?=^#|\Z)", t, re.S | re.M)
files = {re.search(r" in (\S+)", b).group(1) for b in blocks if sys.argv[3] in b}
for b in blocks:
    head = b.split("\n")[0]
    if not any(f" in {f} " in head for f in files) or not re.search(r" type (3005|3007|3009) ", head):
        continue
    body = re.sub(r'"[^"\n]*"', lambda m: f"<str {len(m.group(0)) - 2}>", b)
    body = re.sub(r"fixed32 \d+ ", "", body)
    lines = [ln for ln in body.split("\n")[1:] if ln.strip()]
    print(re.sub(r"^#\d+ ", "", head).split(" in ")[0], "|", " ".join(ln.strip() for ln in lines)[:900])
    print()

"""Groups (3008) whose frame differs from their children's bounds: numbers only.
Usage: group_scale.py KN DECK"""

import re
import subprocess
import sys

t = subprocess.run([sys.argv[1], "dump", "--fields", sys.argv[2]], capture_output=True, text=True, check=True).stdout
blocks = {m.group(1): m.group(0) for m in re.finditer(r"^#(\d+) type \d+ .*?(?=^#|\Z)", t, re.S | re.M)}
num = r"fixed32 \d+ \(([-\d.e]+)\)"
geo = re.compile(r"1 \{\s*1: " + num + r"\s*2: " + num + r"\s*\}\s*2 \{\s*1: " + num + r"\s*2: " + num, re.S)


def frame(block):
    m = geo.search(block)
    return tuple(float(v) for v in m.groups()) if m else None


shown = 0
for gid, b in blocks.items():
    if " type 3008 " not in b.split("\n")[0]:
        continue
    g = frame(b)
    kids = [frame(blocks[k]) for k in re.findall(r"^  2 \{\n    1: (\d+)", b, re.M) if k in blocks]
    kids = [k for k in kids if k]
    if not g or not kids:
        continue
    x0 = min(k[0] for k in kids)
    y0 = min(k[1] for k in kids)
    w = max(k[0] + k[2] for k in kids) - x0
    h = max(k[1] + k[3] for k in kids) - y0
    if abs(w - g[2]) > 1 or abs(h - g[3]) > 1:
        shown += 1
        if shown <= 8:
            bounds = [round(x0), round(y0), round(w), round(h)]
            print(f"group #{gid} frame {[round(v) for v in g]} children bounds {bounds} kids {len(kids)}")
print("groups with scaled children:", shown)

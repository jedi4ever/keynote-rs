"""Census over decks listed on stdin: image (3005) objects by component kind (master/slide),
field 7 value and whether drawable field 8 (a label) is set. Counts only."""

import collections
import re
import subprocess
import sys

kn = sys.argv[1]
counts = collections.Counter()
for deck in (line.rstrip("\n") for line in sys.stdin):
    out = subprocess.run([kn, "dump", "--fields", deck], capture_output=True, text=True, check=False).stdout
    for b in re.findall(r"^#\d+ type 3005 .*?(?=^#|\Z)", out, re.S | re.M):
        head = b.split("\n")[0]
        comp = "master" if "TemplateSlide" in head else "slide" if "/Slide" in head else "other"
        f7 = re.search(r"^  7: (\d+)", b, re.M)
        label = bool(re.search(r"^    8: \"", b, re.M))
        counts[(comp, f7.group(1) if f7 else None, label)] += 1
for k, v in counts.most_common():
    print(v, k)

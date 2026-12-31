"""Census of image objects (type 3005) by file kind (TemplateSlide vs Slide) and field 7,
plus whether slide drawables (slide field 7) reference them. Numbers only.
Usage: image_flag_census.py KN < deck paths"""

import collections
import re
import subprocess
import sys

counts = collections.Counter()
for deck in (line.rstrip("\n") for line in sys.stdin):
    dump = [sys.argv[1], "dump", "--fields", "--type", "3005", deck]
    out = subprocess.run(dump, capture_output=True, text=True, check=False).stdout
    for block in re.split(r"^(?=#)", out, flags=re.M):
        head = block.split("\n", 1)[0]
        where = re.search(r" in Index/([A-Za-z]+)", head)
        if not where:
            continue
        flag = re.search(r"^  7: (\d+)$", block, re.M)
        counts[(where.group(1), flag.group(1) if flag else "-")] += 1
for key, count in sorted(counts.items()):
    print(*key, count)

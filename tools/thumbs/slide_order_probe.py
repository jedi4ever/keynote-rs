"""Slide objects (type 5): does another top-level field hold the same drawable ids as field 7
in a different order? Numbers only. Usage: slide_order_probe.py KN DECK"""

import collections
import re
import subprocess
import sys

dump = subprocess.run(
    [sys.argv[1], "dump", "--fields", "--type", "5", sys.argv[2]], capture_output=True, text=True, check=False
)
same, differ, fields_seen = collections.Counter(), collections.Counter(), collections.Counter()
examples = []
for block in re.split(r"^(?=#)", dump.stdout, flags=re.M):
    refs = collections.defaultdict(list)
    for field, body in re.findall(r"^  (\d+) \{\n((?:    .*\n)+?)  \}", block, re.M):
        ids = re.findall(r"^    1: (\d+)$", body, re.M)
        if len(ids) == 1 and body.count("\n") == 1:
            refs[field].append(ids[0])
    for field in refs:
        fields_seen[field] += 1
    base = refs.get("7")
    if not base or len(base) < 2:
        continue
    for field, ids in refs.items():
        if field != "7" and sorted(ids) == sorted(base):
            if ids == base:
                same[field] += 1
            else:
                differ[field] += 1
                if len(examples) < 4:
                    examples.append((field, [base.index(i) for i in ids]))
print("ref-list fields", dict(fields_seen))
print("same order as 7", dict(same), "different order", dict(differ))
print("examples (field, positions in field 7)", examples)

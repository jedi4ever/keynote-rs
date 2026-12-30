"""Census over Keynote 6+ decks listed on stdin: how many decks / objects have each object type
(registry type ids from `kn dump`). Counts only."""

import collections
import re
import subprocess
import sys

kn = sys.argv[1]
objects = collections.Counter()
decks = collections.Counter()
n = 0
for deck in (line.rstrip("\n") for line in sys.stdin):
    out = subprocess.run([kn, "dump", deck], capture_output=True, text=True, check=False).stdout
    types = re.findall(r"^#\d+ type (\d+) ", out, re.M)
    if not types:
        continue
    n += 1
    objects.update(types)
    decks.update(set(types))
print("iwa decks", n)
for t, c in sorted(decks.items(), key=lambda kv: -kv[1]):
    print(t, "decks", c, "objects", objects[t])

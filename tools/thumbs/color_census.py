"""Count colour messages ({1: 1, 3..6 floats}) by their field 12 value, in `kn dump --fields` output."""

import collections
import re
import sys

text = sys.stdin.read()
counts = collections.Counter()
pattern = re.compile(
    r"^(\s+)1: 1\n\1(?:2: [^\n]*\n\1)?3: fixed32 [^\n]*\n\1(?:4: fixed32 [^\n]*\n\1)?(?:5: fixed32 [^\n]*\n\1)?"
    r"(?:6: fixed32 [^\n]*\n)?(?:\1(\d+): ([^\n]*)\n)?",
    re.M,
)
for m in pattern.finditer(text):
    counts[(m.group(2), (m.group(3) or "")[:12])] += 1
for key, value in counts.most_common(8):
    print(value, key)

"""Census of property field numbers in character styles (type 2021, field 11) and paragraph
styles (type 2022, fields 11 and 12) of the decks on stdin: counts of styles setting each
field, plus the distinct small values of scalar fields. Field numbers and numbers only.
Usage: char_fields.py KN < deck paths"""

import collections
import re
import subprocess
import sys

kn = sys.argv[1]
fields = collections.Counter()
values = collections.defaultdict(collections.Counter)
for deck in (line.rstrip("\n") for line in sys.stdin):
    for type_id in ("2021", "2022"):
        dump = [kn, "dump", "--fields", "--type", type_id, deck]
        out = subprocess.run(dump, capture_output=True, text=True, check=False).stdout
        block = None
        for line in out.splitlines():
            top = re.match(r"^  (\d+)( \{|:)", line)
            if top:
                block = top.group(1) if top.group(1) in ("11", "12") and top.group(2) == " {" else None
                continue
            inner = re.match(r"^    (\d+)(?:: (.*)| \{)$", line)
            if block and inner:
                key = f"{type_id}.{block}.{inner.group(1)}"
                fields[key] += 1
                value = inner.group(2)
                as_float = re.fullmatch(r"fixed32 \d+ \((.*)\)", value or "")
                value = as_float.group(1) if as_float else value
                if value is not None and re.fullmatch(r"-?[0-9.]+", value):
                    values[key][value] += 1
for key, count in sorted(fields.items(), key=lambda kv: [int(x) for x in kv[0].split(".")]):
    top = ", ".join(f"{v} x{c}" for v, c in values[key].most_common(6))
    print(f"{key}\t{count}\t{top}")

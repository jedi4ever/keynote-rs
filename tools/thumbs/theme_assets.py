"""Census of data records that name an application theme asset instead of a file (package
metadata 11006, field 4 entries with field 5 and no stored name in the package).
Prints asset path, decks naming it, and how many of those decks do not hold the file.
Asset paths are Apple's theme names, not deck content. Usage: theme_assets.py KN < deck paths
"""

import collections
import re
import subprocess
import sys
import zipfile

kn = sys.argv[1]
named = collections.Counter()
missing = collections.Counter()
decks = 0
for deck in (line.rstrip("\n") for line in sys.stdin):
    dump = [kn, "dump", "--fields", "--type", "11006", deck]
    out = subprocess.run(dump, capture_output=True, text=True, check=False).stdout
    try:
        names = set(zipfile.ZipFile(deck).namelist())
    except (zipfile.BadZipFile, IsADirectoryError, FileNotFoundError):
        continue
    decks += 1
    seen = set()
    for block in re.findall(r"^  4 \{\n(.*?)^  \}", out, flags=re.S | re.M):
        asset = re.search(r'^    5: "([^"]*)"', block, flags=re.M)
        if not asset:
            continue
        stored = re.findall(r'^    [34]: "([^"]*)"', block, flags=re.M)
        here = any(f"Data/{name}" in names for name in stored)
        seen.add((asset.group(1), here))
    for asset, here in seen:
        named[asset] += 1
        missing[asset] += not here
print(f"decks {decks}, assets {len(named)}, never stored {sum(1 for a in named if missing[a] == named[a])}")
for asset, count in named.most_common(60):
    print(f"{count}\t{missing[asset]}\t{asset}")

"""Print the 'trak' (tracking) table of each face in a TrueType collection: per face name,
units per em, and the tracking values (font units) per point size for track 0 (normal).
Usage: trak_probe.py FONT.ttc"""

import pathlib
import struct
import sys

data = pathlib.Path(sys.argv[1]).read_bytes()


def tables(offset):
    count = struct.unpack(">H", data[offset + 4 : offset + 6])[0]
    out = {}
    for i in range(count):
        tag, _, start, length = struct.unpack(">4sLLL", data[offset + 12 + 16 * i : offset + 28 + 16 * i])
        out[tag.decode("latin1")] = (start, length)
    return out


def name_of(table):
    start, _ = table
    _, count, strings = struct.unpack(">HHH", data[start : start + 6])
    for i in range(count):
        platform, _, _, name_id, length, offset = struct.unpack(
            ">HHHHHH", data[start + 6 + 12 * i : start + 18 + 12 * i]
        )
        if name_id == 4:
            raw = data[start + strings + offset : start + strings + offset + length]
            return raw.decode("utf-16-be" if platform != 1 else "mac-roman", errors="replace")
    return "?"


if data[:4] == b"ttcf":
    count = struct.unpack(">L", data[8:12])[0]
    offsets = struct.unpack(f">{count}L", data[12 : 12 + 4 * count])
else:
    offsets = [0]
for offset in offsets:
    t = tables(offset)
    em = struct.unpack(">H", data[t["head"][0] + 18 : t["head"][0] + 20])[0]
    name = name_of(t["name"])
    if "trak" not in t:
        print(f"{name}: units/em {em}, no trak table")
        continue
    start = t["trak"][0]
    _, _, horiz, _, _ = struct.unpack(">LHHHH", data[start : start + 12])
    if not horiz:
        print(f"{name}: trak without horizontal data")
        continue
    base = start + horiz
    n_tracks, n_sizes, size_offset = struct.unpack(">HHL", data[base : base + 8])
    sizes = [
        v / 65536 for v in struct.unpack(f">{n_sizes}l", data[start + size_offset : start + size_offset + 4 * n_sizes])
    ]
    for i in range(n_tracks):
        track, _, values_at = struct.unpack(">lHH", data[base + 8 + 8 * i : base + 16 + 8 * i])
        values = struct.unpack(f">{n_sizes}h", data[start + values_at : start + values_at + 2 * n_sizes])
        if track == 0:
            pairs = " ".join(f"{s:g}pt:{v}" for s, v in zip(sizes, values, strict=True))
            print(f"{name}: units/em {em}, track 0: {pairs}")

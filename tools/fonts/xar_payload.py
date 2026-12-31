"""Print 'offset length encoding' of the Payload inside a xar (.pkg) file. Usage: xar_payload.py PKG"""

import re
import struct
import sys
import zlib

with open(sys.argv[1], "rb") as f:
    magic, header, _version, toc_len, _toc_raw, _ck = struct.unpack(">4sHHQQI", f.read(28))
    assert magic == b"xar!"
    f.seek(header)
    toc = zlib.decompress(f.read(toc_len)).decode()
for block in re.findall(r"<file .*?</file>", toc, re.S):
    if "<name>Payload</name>" in block:
        data = re.search(r"<data>.*?</data>", block, re.S).group(0)
        offset = int(re.search(r"<offset>(\d+)</offset>", data).group(1))
        length = int(re.search(r"<length>(\d+)</length>", data).group(1))
        encoding = re.search(r'<encoding style="([^"]+)"', data).group(1)
        print(header + toc_len + offset, length, encoding)

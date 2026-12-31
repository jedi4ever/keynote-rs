"""Pull named font files out of a macOS installer package (its Payload is a pbzx-wrapped
cpio stream). Usage: pbzx_fonts.py PKG OUTDIR OFFSET NAME...  (OFFSET from xar_payload.py;
NAME is a file name under a Fonts folder, such as HelveticaNeue.ttc)"""

import lzma
import os
import pathlib
import struct
import sys

WANT = set(sys.argv[4:])


def chunks(f):
    assert f.read(4) == b"pbzx"
    f.read(8)
    while True:
        head = f.read(16)
        if len(head) < 16:
            return
        _flags, size = struct.unpack(">QQ", head)
        data = f.read(size)
        yield lzma.decompress(data) if data[:6] == b"\xfd7zXZ\x00" else data


class Stream:
    def __init__(self, gen):
        self.gen, self.buf, self.pos = gen, b"", 0

    def read(self, n):
        out = []
        while n:
            if self.pos >= len(self.buf):
                self.buf, self.pos = next(self.gen, None), 0
                if self.buf is None:
                    self.buf = b""
                    break
            part = self.buf[self.pos : self.pos + n]
            self.pos += len(part)
            n -= len(part)
            out.append(part)
        return b"".join(out)


def main(payload, outdir):
    source = pathlib.Path(payload).open("rb")  # noqa: SIM115 (read to the end of the run)
    if len(sys.argv) > 3 and sys.argv[3] != "0":
        source.seek(int(sys.argv[3]))
    s = Stream(chunks(source))
    found = 0
    while True:
        head = s.read(76)
        if len(head) < 76 or head[:6] != b"070707":
            break
        namesize, filesize = int(head[59:65], 8), int(head[65:76], 8)
        name = s.read(namesize).rstrip(b"\0").decode("utf-8", "replace")
        if name == "TRAILER!!!":
            break
        base = os.path.basename(name)
        if base in WANT and "/Fonts/" in name:
            with open(os.path.join(outdir, base), "wb") as out:
                left = filesize
                while left:
                    part = s.read(min(left, 1 << 20))
                    out.write(part)
                    left -= len(part)
            found += 1
            print("got", base, filesize)
        else:
            left = filesize
            while left:
                left -= len(s.read(min(left, 1 << 22)))
    print("fonts found", found)


main(sys.argv[1], sys.argv[2])

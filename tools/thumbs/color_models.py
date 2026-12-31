"""Census of colour messages in `kn dump --fields` output: model (field 1), stored fields, space.

A colour message is a block whose direct fields are a small varint 1 plus fixed32 floats among
fields 3 to 11 (3..6 = r, g, b, a in the colour model 1). Prints counts only, keyed by
(model, field numbers present, field 12 value), so models other than 1 (grey, CMYK) and
extra fields show up. Usage: `kn dump --fields DECK | python3 color_models.py` (several
dumps may be concatenated on standard input).
"""

import collections
import re
import sys

LINE = re.compile(r"^(\s*)(\d+): (.*)$")
OPEN = re.compile(r"^(\s*)(\d+) \{$")


def blocks(lines):
    """Yield the direct `(field, value)` pairs of every `{ }` block."""
    stack = [[]]
    for raw in lines:
        line = raw.rstrip("\n")
        if OPEN.match(line):
            stack.append([])
        elif line.strip() == "}":
            if len(stack) > 1:
                yield stack.pop()
        else:
            m = LINE.match(line)
            if m:
                stack[-1].append((int(m.group(2)), m.group(3)))


def colour_key(fields):
    """`(model, fields, space)` when `fields` look like a colour message, else None."""
    numbers = [n for n, _ in fields]
    if not numbers or numbers[0] != 1 or not fields[0][1].isdigit() or int(fields[0][1]) > 8:
        return None
    floats = [n for n, v in fields if v.startswith("fixed32") and 3 <= n <= 11]
    if not floats or any(n not in (1, 2, 12) and not 3 <= n <= 11 for n in numbers):
        return None
    if any(3 <= n <= 11 and not v.startswith("fixed32") for n, v in fields):
        return None
    space = next((v for n, v in fields if n == 12), "-")
    return (int(fields[0][1]), tuple(sorted(set(numbers))), space)


def main():
    counts = collections.Counter(filter(None, (colour_key(b) for b in blocks(sys.stdin))))
    for (model, numbers, space), count in sorted(counts.items(), key=lambda kv: -kv[1]):
        print(f"{count}\tmodel {model}\tfields {','.join(map(str, numbers))}\tspace {space}")


if __name__ == "__main__":
    main()

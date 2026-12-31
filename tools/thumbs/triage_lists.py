"""List categories for `triage.py`: what kind of list labels a slide has (names only).

The page marks each label `class="label"`; picture bullets carry `data-label="picture"`
(drawn from the deck), `data-label="theme"` (a measured stand-in for a picture of
Keynote's own theme) or `data-label="dot"` (no picture known). The deck's generation
comes from `kn info` and is added per deck by `triage.py` (`generation_features`).
"""

import re
import subprocess

LABEL = re.compile(r'<span class="label"([^>]*)>(.*?)</span>', re.S)
LEVEL = re.compile(r"padding-left:([0-9.]+)px;")


def list_features(section):
    """Label kinds on one slide: picture bullet, numbered list, list levels."""
    found = set()
    labels = LABEL.findall(section)
    if not labels:
        return found
    for attributes, text in labels:
        kind = re.search(r'data-label="([a-z]+)"', attributes)
        if kind:
            found.add("picture bullet")
            found.add(f"picture bullet ({kind.group(1)})")
        elif re.fullmatch(r"\(?[0-9A-Za-z]{1,6}[.)]", text.strip()):
            found.add("numbered list")
        else:
            found.add("text bullet")
    starts = [p.group(1) for p in re.finditer(r'<p ([^>]*)>\s*<span class="label"', section)]
    indents = {m.group(1) for m in map(LEVEL.search, starts) if m}
    if len(indents) > 1:
        found.add("two or more list levels")
    if len(starts) > 6:
        found.add("more than 6 list items")
    return found


def generation_features(kn, deck, found):
    """`found` plus the deck's generation for slides with list labels."""
    if "text bullet" not in found and "picture bullet" not in found and "numbered list" not in found:
        return found
    return found | {f"{generation(kn, deck)} list"}


_GENERATIONS = {}


def generation(kn, deck):
    """`Keynote 1`, `Keynote 2-5` or `Keynote 6+`, from `kn info` (cached per deck)."""
    if deck not in _GENERATIONS:
        done = subprocess.run([kn, "info", deck], capture_output=True, text=True, check=False)
        name = re.search(r"^generation: (.*)$", done.stdout, re.M)
        _GENERATIONS[deck] = name.group(1).strip() if name else "unknown"
    return _GENERATIONS[deck]

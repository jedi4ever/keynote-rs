"""The timelapse's capability checklist and captions, loaded from docs/history/*.toml.

The data lives in docs/history/capabilities.toml and captions.toml (edit those, not this file);
this module turns them into the shapes the timelapse and the README writer use, with times as
'MM-DD HH:MM' stamps for `data.t`.
"""

import tomllib
from pathlib import Path

HISTORY = Path(__file__).resolve().parents[2] / "docs" / "history"
PARTIAL, DONE = "partial", "done"


def load(name: str) -> dict:
    """One TOML file from docs/history."""
    with (HISTORY / f"{name}.toml").open("rb") as f:
        return tomllib.load(f)


def stamp(at: str) -> str:
    """'2026-12-30 07:19' -> '12-30 07:19'."""
    return at[5:]


def _columns() -> list[tuple[str, list[tuple[str, list[tuple[str, str]]]]]]:
    columns = []
    for group in load("capabilities")["group"]:
        items = []
        for cap in group["capability"]:
            steps = [(stamp(s["at"]), s["state"]) for s in cap["steps"]]
            if not steps or any(state not in (PARTIAL, DONE) for _, state in steps):
                raise ValueError(f"capability {cap['name']!r}: each step must be partial or done")
            items.append((cap["name"], steps))
        columns.append((group["title"], items))
    return columns


# column title -> [(tile label, [(time, state), ...])]
COLUMNS = _columns()
# The caption under the clock: the latest of these at each moment.
CAPTIONS = [(stamp(c["at"]), c["text"]) for c in load("captions")["caption"]]

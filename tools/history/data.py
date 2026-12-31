"""The project's measurements over time, loaded from docs/history/measurements.toml.

One source for the progress chart and the timelapse. Edit the TOML file, not this module.
The numbers are the ones in docs/HISTORY.md (each from a commit on main, measured then);
times are UTC. Private and downloaded-deck numbers are aggregate counts only.
"""

from datetime import datetime

from capabilities import load, stamp


def t(when: str) -> datetime:
    """'12-30 07:19' -> a datetime in 2026."""
    return datetime.strptime("2026-" + when, "%Y-%m-%d %H:%M")


Series = tuple[str, str, list[tuple[str, float]], str]


def _series(rows: list[dict]) -> list[Series]:
    """(label, colour, [(time, percent)], 'matching/of' at the last point) per row."""
    out = []
    for r in rows:
        points = [(stamp(p["at"]), p["matching"] / p["of"] * 100) for p in r["points"]]
        last = r["points"][-1]
        out.append((r["label"], r["colour"], points, f"{last['matching']:,}/{last['of']:,}"))
    return out


def _deck_set(key: str) -> tuple[dict, list[dict]]:
    """A deck set's latest run (its block) and every run, oldest first, times as stamps."""
    block = _DATA[key]
    latest = {**block, "at": stamp(block["at"])}
    runs = [{**p, "at": stamp(p["at"])} for p in block.get("earlier", [])]
    return latest, [*runs, latest]


_DATA = load("measurements")
# The last moment drawn, and the quiet night (start, end) drawn narrow.
END = t(stamp(_DATA["span"]["end"]))
NIGHT = tuple(t(stamp(at)) for at in _DATA["span"]["night"])
LIBETONYEK = _series(_DATA["libetonyek"])
THUMBNAILS = _series(_DATA["thumbnails"])
PRIVATE, PRIVATE_RUNS = _deck_set("private")
DOWNLOADED, DOWNLOADED_RUNS = _deck_set("downloaded")
# Every private-set measurement, oldest first: (time, slides close).
PRIVATE_POINTS = [(r["at"], r["close"]) for r in PRIVATE_RUNS]
DOWNLOADED_POINTS = [(r["at"], r["close"]) for r in DOWNLOADED_RUNS]
# (name, latest run, [(time, close)], colour) for the deck sets reported as counts only.
DECK_SETS = [
    (f"Private set ({PRIVATE['decks']} decks)", PRIVATE, PRIVATE_POINTS, "#6741d9"),
    (f"Downloaded decks ({DOWNLOADED['decks']})", DOWNLOADED, DOWNLOADED_POINTS, "#c92a2a"),
]
JUMPS = [{**j, "at": stamp(j["at"])} for j in _DATA["jump"]]
MILESTONES = [(stamp(r["at"]), r["label"]) for r in _DATA["milestone"]]
# label -> [(time, matching, of)], for the timelapse's counters.
COUNTS = {
    r["label"]: [(stamp(p["at"]), p["matching"], p["of"]) for p in r["points"]]
    for r in _DATA["libetonyek"] + _DATA["thumbnails"]
}


def private_percent() -> float:
    """The private set's slides close to Keynote's thumbnails, in percent."""
    return PRIVATE["close"] / PRIVATE["slides"] * 100


def value_at(points: list[tuple[str, float]], when: datetime) -> float | None:
    """The series' value at `when` (the last measurement before it), None before the first."""
    seen = [v for at, v in points if t(at) <= when]
    return seen[-1] if seen else None

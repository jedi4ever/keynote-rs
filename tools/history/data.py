"""The project's measurements over time, loaded from docs/history/measurements.toml.

One source for the progress chart and the timelapse. Edit the TOML file, not this module.
The numbers are the ones in docs/HISTORY.md (each from a commit on main, measured then);
times are UTC. Private-set numbers are aggregate counts only.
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


_DATA = load("measurements")
LIBETONYEK = _series(_DATA["libetonyek"])
THUMBNAILS = _series(_DATA["thumbnails"])
PRIVATE = {**_DATA["private"], "at": stamp(_DATA["private"]["at"])}
# Every private-set measurement, oldest first: (time, slides close).
PRIVATE_POINTS = [(stamp(p["at"]), p["close"]) for p in _DATA["private"].get("earlier", [])]
PRIVATE_POINTS.append((PRIVATE["at"], PRIVATE["close"]))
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

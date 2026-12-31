"""A time axis over the project's days, with the quiet night drawn narrow.

The chart and the timelapse place moments with `x`: hours since START, except that the night
in docs/history/measurements.toml (`[span] night`, no commits) takes only NIGHT_HOURS.
"""

from datetime import datetime, timedelta

from data import END, NIGHT, t

START = t("12-30 07:00")
NIGHT_HOURS = 0.8


def _hours(when: datetime) -> float:
    return (when - START).total_seconds() / 3600


def x(when: datetime) -> float:
    """Hours since START, with the night squeezed to NIGHT_HOURS."""
    a, b = (_hours(n) for n in NIGHT)
    h = _hours(when)
    if h <= a:
        return h
    if h >= b:
        return h - (b - a) + NIGHT_HOURS
    return a + (h - a) / (b - a) * NIGHT_HOURS


def ticks(every: int = 2) -> list[tuple[float, str]]:
    """(x, 'HH:MM') for each whole `every` hours outside the night, up to END."""
    out = []
    when = START.replace(minute=0) + timedelta(hours=1)
    while when <= END:
        clear = timedelta(minutes=30)
        if when.hour % every == 0 and not NIGHT[0] - clear < when < NIGHT[1] + clear:
            out.append((x(when), f"{when:%H:%M}"))
        when += timedelta(hours=1)
    return out


def days() -> list[tuple[float, float, str]]:
    """(x from, x to, 'Wednesday 30 December') for each day's stretch on the axis."""
    out = []
    first = START
    while first <= END:
        last = min(END, first.replace(hour=23, minute=59))
        lo, hi = max(first, START), min(last, END)
        if first.date() == NIGHT[1].date():
            lo = max(lo, NIGHT[1])
        out.append((x(lo), x(hi), f"{first:%A %d %B}".replace(" 0", " ")))
        first = (first + timedelta(days=1)).replace(hour=0, minute=0)
    return out

"""Render docs/media/timelapse.{mp4,gif,png}: the capability checklist going green over the days.

Usage: uv run --with matplotlib tools/history/timelapse.py [OUT_DIR]   (default docs/media)

One frame per STEP of project time from just before the first commit to the end of the span
in docs/history/measurements.toml (20 frames a second), faster through quiet stretches and
the night, then the final board held and a title banner. Frames go to a temporary directory
under $TMPDIR, deleted afterwards; the system ffmpeg encodes the MP4 (H.264) and the GIF.
Data: docs/history/capabilities.toml, captions.toml and measurements.toml. Public data and
the aggregate private and downloaded-deck counts of docs/HISTORY.md only.
"""

import os
import shutil
import subprocess
import sys
import tempfile
from datetime import timedelta
from pathlib import Path

import matplotlib as mpl

mpl.use("agg")
import matplotlib.pyplot as plt  # noqa: E402
from capabilities import CAPTIONS, COLUMNS, DONE  # noqa: E402
from data import COUNTS, DECK_SETS, END, NIGHT, t  # noqa: E402
from timelapse_draw import frame, state_at  # noqa: E402

FPS = 20
STEP, QUIET_STEP, NIGHT_STEP = timedelta(minutes=2), timedelta(minutes=8), timedelta(minutes=20)
FIRST = t(min(at for at, _ in CAPTIONS))  # the first commit
# Every moment something changes on the board: steps, captions, measurements.
EVENTS = sorted(
    {t(at) for _, items in COLUMNS for _, steps in items for at, _ in steps}
    | {t(at) for at, _ in CAPTIONS}
    | {t(at) for points in COUNTS.values() for at, _, _ in points}
    | {t(at) for _, _, points, _ in DECK_SETS for at, _ in points}
)
LAST = max(END, EVENTS[-1])
START = FIRST - timedelta(minutes=9)
HOLD_S, TITLE_S = 1.5, 5.0
FFMPEG = shutil.which("ffmpeg") or "/usr/bin/ffmpeg"


def step_after(now):
    """Slow near a change on the board, fast through quiet stretches and the night."""
    if NIGHT[0] <= now < NIGHT[1]:
        return NIGHT_STEP
    upcoming = [e for e in EVENTS if e > now]
    recent = [e for e in EVENTS if e <= now]
    near = (upcoming and upcoming[0] - now <= timedelta(minutes=20)) or (
        recent and now - recent[-1] <= timedelta(minutes=12)
    )
    return STEP if near else QUIET_STEP


def moments():
    """(time, overlay, copies) for every rendered frame, in order."""
    now = START
    while now <= LAST:
        yield now, None, 1
        now += step_after(now)
    yield LAST, None, int(HOLD_S * FPS)
    tiles = [state_at(steps, LAST)[0] for _, items in COLUMNS for _, steps in items]
    days = (LAST.date() - FIRST.date()).days + 1
    span = f"{FIRST:%d %b %H:%M} → {LAST:%d %b %H:%M} UTC"
    sub = f"{span} · {tiles.count(DONE)} of {len(tiles)} capabilities green"
    yield LAST, (f"keynote-rs in {days} days", sub), int(TITLE_S * FPS)


def render(frames: Path) -> int:
    fig = plt.figure(figsize=(12.8, 7.2), dpi=100, facecolor="#ffffff")
    n = 0
    for now, overlay, copies in moments():
        frame(fig, now, (START, LAST), overlay)
        first = frames / f"{n:05d}.png"
        fig.savefig(first, facecolor="#ffffff")
        for k in range(1, copies):
            os.link(first, frames / f"{n + k:05d}.png")
        n += copies
    plt.close(fig)
    return n


def ffmpeg(*args: str) -> None:
    subprocess.run([FFMPEG, "-hide_banner", "-loglevel", "error", "-y", *args], check=True)


def encode(frames: Path, out: Path, count: int) -> None:
    src = ["-framerate", str(FPS), "-i", str(frames / "%05d.png")]
    ffmpeg(
        *src,
        *("-c:v", "libx264", "-preset", "slow", "-crf", "26", "-pix_fmt", "yuv420p"),
        *("-movflags", "+faststart", str(out / "timelapse.mp4")),
    )
    gif = (
        "fps=10,scale=800:-1:flags=lanczos,split[a][b];[a]palettegen=max_colors=96[p];"
        "[b][p]paletteuse=dither=none:diff_mode=rectangle"
    )
    ffmpeg(*src, "-vf", gif, str(out / "timelapse.gif"))
    # The poster: the final state, without the title banner.
    shutil.copy(frames / f"{count - int(TITLE_S * FPS) - 1:05d}.png", out / "timelapse.png")


def main(out: Path) -> None:
    with tempfile.TemporaryDirectory(prefix="timelapse-") as tmp:
        count = render(Path(tmp))
        encode(Path(tmp), out, count)
    for name in ("timelapse.mp4", "timelapse.gif", "timelapse.png"):
        size = (out / name).stat().st_size
        print(f"{out / name}: {size / 1e6:.2f} MB")
    print(f"{count} frames, {count / FPS:.1f} s")


if __name__ == "__main__":
    main(Path(sys.argv[1] if len(sys.argv) > 1 else "docs/media"))

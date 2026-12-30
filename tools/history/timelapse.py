"""Render docs/media/timelapse.{mp4,gif,png}: the capability checklist going green over the day.

Usage: uv run --with matplotlib tools/history/timelapse.py [OUT_DIR]   (default docs/media)

One frame per minute of project time from 30 Dec 07:10 to just after the last step in
docs/history (20 frames a second, so a second of video is 20 project minutes), then the final
board held and a title banner. Frames go to a temporary directory under $TMPDIR, deleted
afterwards; the system ffmpeg encodes the MP4 (H.264) and the GIF.
Data: docs/history/capabilities.toml, captions.toml and measurements.toml. Public data and
the aggregate private counts of docs/HISTORY.md only.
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
from data import PRIVATE, t  # noqa: E402
from timelapse_draw import frame, state_at  # noqa: E402

FPS, STEP = 20, timedelta(minutes=1)
FIRST = t(min(at for at, _ in CAPTIONS))  # the first commit
# The last step, caption or measurement in docs/history decides where the video ends.
LAST = max(t(at) for _, items in COLUMNS for _, steps in items for at, _ in steps)
LAST = max(LAST, t(PRIVATE["at"]), *(t(at) for at, _ in CAPTIONS))
START, END = FIRST - timedelta(minutes=9), LAST + timedelta(minutes=8)
HOLD_S, TITLE_S = 1.5, 5.0
FFMPEG = shutil.which("ffmpeg") or "/usr/bin/ffmpeg"


def moments():
    """(time, overlay, copies) for every rendered frame, in order."""
    now = START
    while now <= END:
        yield now, None, 1
        now += STEP
    yield END, None, int(HOLD_S * FPS)
    tiles = [state_at(steps, END)[0] for _, items in COLUMNS for _, steps in items]
    minutes = round((LAST - FIRST).total_seconds() / 60)
    span = f"{FIRST:%d %b %H:%M} → {LAST:%H:%M} UTC"
    sub = f"{span} · {tiles.count(DONE)} of {len(tiles)} capabilities green"
    yield END, (f"keynote-rs: {minutes // 60} h {minutes % 60:02d} min", sub), int(TITLE_S * FPS)


def render(frames: Path) -> int:
    fig = plt.figure(figsize=(12.8, 7.2), dpi=100, facecolor="#ffffff")
    n = 0
    for now, overlay, copies in moments():
        frame(fig, now, (START, END), overlay)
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

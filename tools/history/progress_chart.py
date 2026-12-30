"""Draw docs/media/progress.svg: the project's measurements over its one day, with milestones.

Usage: uv run --with matplotlib tools/history/progress_chart.py [OUT.svg]

Top: the milestones. Middle: facts matching libetonyek's output, one line per fact, each
starting when its differential was written. Bottom: rendered slides close to Keynote's own
thumbnails (public test set; one private deck before and after the colour-profile fix; the
private set as counts). The numbers live in docs/history/measurements.toml (via data.py).
"""

import sys
from datetime import datetime

import matplotlib as mpl
from data import JUMPS, LIBETONYEK, MILESTONES, PRIVATE, PRIVATE_POINTS, THUMBNAILS, private_percent, t

mpl.use("svg")
import matplotlib.dates as mdates  # noqa: E402
import matplotlib.pyplot as plt  # noqa: E402

mpl.rcParams["svg.fonttype"] = "none"  # keep text as text in the SVG
mpl.rcParams["svg.hashsalt"] = "keynote-rs"  # stable ids, so re-runs give the same file
mpl.rcParams["font.size"] = 9

START, LAST, END = t("12-30 07:00"), t("12-30 22:34"), t("12-30 22:50")


def spread(values: list[float], gap: float, low: float) -> list[float]:
    """Label heights near `values`, at least `gap` apart and not below `low`."""
    order = sorted(range(len(values)), key=lambda i: values[i], reverse=True)
    placed = [0.0] * len(values)
    y = float("inf")
    for i in order:
        y = min(values[i], y)
        placed[i] = y
        y -= gap
    shift = low - min(placed)
    return [p + shift for p in placed] if shift > 0 else placed


def label(ax, xy: tuple[datetime, float], label_y: float, text: str, colour: str) -> None:
    """A bold name at the right end of a line, with a thin leader line to its last point."""
    ax.annotate(
        text,
        xy,
        xytext=(mdates.date2num(END) + 0.004, label_y),
        ha="left",
        va="center",
        color=colour,
        fontweight="bold",
        fontsize=8.5,
        annotation_clip=False,
        arrowprops={"arrowstyle": "-", "color": colour, "lw": 0.6, "shrinkA": 0, "shrinkB": 2, "relpos": (0, 0.5)},
    )


def draw(ax, series, gap: float, low: float) -> None:
    """Step lines with a dot at each measurement and a name label at the right end."""
    ends = []
    for name, colour, points, count in series:
        xs = [t(s) for s, _ in points]
        ys = [p for _, p in points]
        ax.step([*xs, LAST], [*ys, ys[-1]], where="post", color=colour, linewidth=2)
        ax.plot(xs, ys, "o", color=colour, markersize=4)
        ends.append((LAST, ys[-1], f"{name}: {count}", colour))
    heights = spread([e[1] for e in ends], gap=gap, low=low)
    for (x, y, text, colour), label_y in zip(ends, heights, strict=True):
        label(ax, (x, y), label_y, text, colour)


def thumbnails(ax) -> None:
    """Public line, the colour-profile jump of one private deck, and the private set's dot."""
    draw(ax, THUMBNAILS, gap=8, low=5)
    for jump in JUMPS:
        x, before, after = t(jump["at"]), jump["before"] / jump["of"] * 100, jump["after"] / jump["of"] * 100
        ax.annotate("", (x, after), xytext=(x, before), arrowprops={"arrowstyle": "-|>", "color": "#e8590c", "lw": 2})
        ax.text(
            x - (END - START) * 0.012,
            (before + after) / 2,
            f"{jump['label']}\n{jump['before']} → {jump['after']} of {jump['of']} slides close",
            ha="right",
            va="center",
            color="#e8590c",
            fontsize=8.5,
        )
    x, y = t(PRIVATE["at"]), private_percent()
    xs = [t(when) for when, _ in PRIVATE_POINTS]
    ys = [close / PRIVATE["slides"] * 100 for _, close in PRIVATE_POINTS]
    ax.plot(xs, ys, "-D", color="#6741d9", markersize=6, linewidth=1.5)
    name = f"Private set ({PRIVATE['decks']} decks): {PRIVATE['close']:,}/{PRIVATE['slides']:,}"
    label(ax, (x, y), y, name, "#6741d9")
    ax.text(
        x - (END - START) * 0.012,
        y - 40,
        f"{PRIVATE['partial']:,} partial, {PRIVATE['different']:,} different\n"
        f"median difference {PRIVATE['median_percent']} %",
        ha="right",
        va="center",
        color="#6741d9",
        fontsize=8.5,
    )
    ax.text(t("12-30 07:30"), 45, "no renderer yet: nothing to compare", color="#999999", fontsize=9)


def main(out: str) -> None:
    fig, (strip, top, bottom) = plt.subplots(
        3, 1, figsize=(12, 9), dpi=100, sharex=True, gridspec_kw={"height_ratios": [1.5, 3.6, 2.6]}
    )
    for ax in (strip, top, bottom):
        for when, _ in MILESTONES:
            ax.axvline(t(when), color="#d0d0d0", linewidth=0.8, linestyle="--", zorder=0)
        for side in ("top", "right"):
            ax.spines[side].set_visible(False)
    strip.set_ylim(0, 1)
    strip.axis("off")
    for when, text in MILESTONES:
        strip.text(t(when), 0.03, text, rotation=90, ha="center", va="bottom", fontsize=8.5, color="#444444")
    fig.suptitle("keynote-rs in one day: two rulers, libetonyek's output and Keynote's own thumbnails", fontsize=12)

    draw(top, LIBETONYEK, gap=4.6, low=42)
    top.set_ylim(40, 103)
    top.set_yticks(range(40, 101, 10))
    top.set_ylabel("percent of files")
    top.set_title("Facts matching libetonyek's output, per public test-set file", fontsize=10, loc="left")

    thumbnails(bottom)
    bottom.set_ylim(0, 103)
    bottom.set_yticks(range(0, 101, 20))
    bottom.set_ylabel("percent of slides")
    bottom.set_title("Rendered slides close to Keynote's own thumbnails (<= 3 % of pixels)", fontsize=10, loc="left")

    for ax in (top, bottom):
        ax.grid(axis="y", color="#eeeeee")
    bottom.set_xlim(START, END)
    bottom.xaxis.set_major_locator(mdates.HourLocator())
    bottom.xaxis.set_major_formatter(mdates.DateFormatter("%H:%M"))
    bottom.set_xlabel("30 December 2026, UTC")
    fig.subplots_adjust(left=0.06, right=0.72, top=0.93, bottom=0.07, hspace=0.25)
    fig.savefig(out, metadata={"Date": None})


if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else "docs/media/progress.svg")

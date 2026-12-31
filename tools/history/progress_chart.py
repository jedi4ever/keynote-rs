"""Draw docs/media/progress.svg: the project's measurements over its days, with milestones.

Usage: uv run --with matplotlib tools/history/progress_chart.py [OUT.svg]

Top: the milestones. Middle: facts matching libetonyek's output, one line per fact, each
starting when its differential was written; facts that end on the same share share a label.
Bottom: rendered slides close to Keynote's own thumbnails (public test set; one private deck
before and after the colour-profile fix; the private set and the downloaded decks as counts).
The numbers live in docs/history/measurements.toml (via data.py); its `[span]` sets the end
and the night, which the axis draws narrow (timeaxis.py).
"""

import sys
import textwrap
from datetime import timedelta

import matplotlib as mpl
from data import DECK_SETS, END, JUMPS, LIBETONYEK, MILESTONES, NIGHT, THUMBNAILS, t
from timeaxis import START, days, ticks, x

mpl.use("svg")
import matplotlib.pyplot as plt  # noqa: E402

mpl.rcParams["svg.fonttype"] = "none"  # keep text as text in the SVG
mpl.rcParams["svg.hashsalt"] = "keynote-rs"  # stable ids, so re-runs give the same file
mpl.rcParams["font.size"] = 9

LAST, RIGHT = x(END), x(END + timedelta(minutes=25))
End = tuple[float, str, str]  # (last value, label text, colour)


def spread(values: list[float], heights: list[float], low: float) -> list[float]:
    """Label centres near `values`, each `heights[i]` tall, not overlapping, none below `low`."""
    order = sorted(range(len(values)), key=lambda i: values[i], reverse=True)
    placed = [0.0] * len(values)
    floor = float("inf")
    for i in order:
        placed[i] = min(values[i], floor - heights[i] / 2)
        floor = placed[i] - heights[i] / 2
    shift = low - min(p - h / 2 for p, h in zip(placed, heights, strict=True))
    return [p + shift for p in placed] if shift > 0 else placed


def label(ax, xy: tuple[float, float], label_y: float, text: str, colour: str) -> None:
    """A bold name at the right of the plot, with a thin leader line to its line's end."""
    ax.annotate(
        text,
        xy,
        xytext=(RIGHT + 0.15, label_y),
        ha="left",
        va="center",
        color=colour,
        fontweight="bold",
        fontsize=8.5,
        linespacing=1.15,
        annotation_clip=False,
        arrowprops={"arrowstyle": "-", "color": colour, "lw": 0.6, "shrinkA": 0, "shrinkB": 2, "relpos": (0, 0.5)},
    )


def steps(ax, series) -> list[End]:
    """Step lines with a dot at each measurement; facts ending on the same share share a label."""
    groups: dict[float, list[tuple[str, str, str]]] = {}
    for name, colour, points, count in series:
        xs, ys = [x(t(s)) for s, _ in points], [p for _, p in points]
        ax.step([*xs, LAST], [*ys, ys[-1]], where="post", color=colour, linewidth=2)
        ax.plot(xs, ys, "o", color=colour, markersize=4)
        groups.setdefault(round(ys[-1], 1), []).append((name, count, colour))
    ends = []
    for y, items in groups.items():
        if len(items) == 1:
            name, count, colour = items[0]
            ends.append((y, f"{name}: {count}", colour))
        else:
            head = "every file: " if y >= 99.95 else ""
            text = head + ", ".join(f"{name} {count}" for name, count, _ in items)
            ends.append((y, textwrap.fill(text, 50), "#343a40"))
    return ends


def place(ax, ends: list[End], line: float, low: float) -> None:
    """Labels for `ends`, `line` = one text line's height in the panel's units."""
    heights = [(text.count("\n") + 1) * line + line / 4 for _, text, _ in ends]
    for (y, text, colour), at in zip(ends, spread([e[0] for e in ends], heights, low), strict=True):
        label(ax, (LAST, y), at, text, colour)


def thumbnails(ax) -> None:
    """Public line, the colour-profile jump of one private deck, and the deck sets' lines."""
    ends = steps(ax, THUMBNAILS)
    for jump in JUMPS:
        at, before, after = x(t(jump["at"])), jump["before"] / jump["of"] * 100, jump["after"] / jump["of"] * 100
        ax.annotate("", (at, after), xytext=(at, before), arrowprops={"arrowstyle": "-|>", "color": "#e8590c", "lw": 2})
        text = f"{jump['label']}\n{jump['before']} → {jump['after']} of {jump['of']} slides close"
        ax.text(at - 0.3, (before + after) / 2, text, ha="right", va="center", color="#e8590c", fontsize=8.5)
    for name, latest, points, colour in DECK_SETS:
        xs = [x(t(when)) for when, _ in points]
        ys = [close / latest["slides"] * 100 for _, close in points]
        ax.plot([*xs, LAST], [*ys, ys[-1]], "-", color=colour, linewidth=1.5)
        ax.plot(xs, ys, "D", color=colour, markersize=5)
        text = (
            f"{name}: {latest['close']:,}/{latest['slides']:,}\n"
            f"{latest['partial']:,} partial, {latest['different']:,} different"
        )
        ends.append((ys[-1], text, colour))
    place(ax, ends, line=5.2, low=5)
    ax.text(x(t("12-30 07:30")), 40, "no renderer yet:\nnothing to compare", color="#999999", fontsize=9)


def axis(axes) -> None:
    """Shared x axis: hours, the day under them, the night as a grey band."""
    bottom = axes[-1]
    bottom.set_xlim(x(START), RIGHT)
    marks = ticks()
    bottom.set_xticks([at for at, _ in marks], [text for _, text in marks])
    for lo, hi, day in days():
        bottom.text((lo + hi) / 2, -0.2, f"{day}, UTC", transform=bottom.get_xaxis_transform(), ha="center")
    for ax in axes:
        ax.axvspan(x(NIGHT[0]), x(NIGHT[1]), color="#e9ecef", zorder=0, linewidth=0)
    night = f"night: no commits {NIGHT[0]:%H:%M}-{NIGHT[1]:%H:%M}"
    mid = (x(NIGHT[0]) + x(NIGHT[1])) / 2
    axes[1].text(mid, 42, night, rotation=90, ha="center", va="bottom", fontsize=8, color="#868e96")


def main(out: str) -> None:
    ratios = {"height_ratios": [2.0, 4.8, 3.0]}
    fig, axes = plt.subplots(3, 1, figsize=(13, 11), dpi=100, sharex=True, gridspec_kw=ratios)
    strip, top, bottom = axes
    for ax in axes:
        for when, _ in MILESTONES:
            ax.axvline(x(t(when)), color="#d0d0d0", linewidth=0.8, linestyle="--", zorder=0)
        for side in ("top", "right"):
            ax.spines[side].set_visible(False)
    strip.set_ylim(0, 1)
    strip.axis("off")
    for when, text in MILESTONES:
        strip.text(x(t(when)), 0.03, text, rotation=90, ha="center", va="bottom", fontsize=8.5, color="#444444")
    fig.suptitle("keynote-rs in two days: two rulers, libetonyek's output and Keynote's own thumbnails", fontsize=12)

    place(top, steps(top, LIBETONYEK), line=2.15, low=41)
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
    axis(axes)
    fig.subplots_adjust(left=0.05, right=0.69, top=0.955, bottom=0.075, hspace=0.22)
    fig.savefig(out, metadata={"Date": None})


if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else "docs/media/progress.svg")

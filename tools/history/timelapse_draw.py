"""Draw one timelapse frame (1280 x 720 px) for tools/history/timelapse.py.

Coordinates are pixels from the top left. Colours are colour-blind safe (Okabe-Ito bluish
green and orange), and every state also has its own glyph.
"""

from datetime import datetime, timedelta

import matplotlib as mpl
from capabilities import CAPTIONS, COLUMNS, DONE, PARTIAL
from data import COUNTS, DECK_SETS, JUMPS, LIBETONYEK, NIGHT, THUMBNAILS, t
from matplotlib.patches import Rectangle
from timeaxis import x

mpl.rcParams["font.family"] = ["Liberation Sans", "DejaVu Sans"]
NARROW = ["Liberation Sans Narrow", "DejaVu Sans"]
INK, MUTED, FAINT, BG, BAR = "#212529", "#6c757d", "#adb5bd", "#ffffff", "#0072b2"
FILL = {None: "#e9ecef", PARTIAL: "#e69f00", DONE: "#009e73"}
TEXT = {None: "#5c636a", PARTIAL: "#2b1d00", DONE: "#ffffff"}
GLYPH = {None: "○", PARTIAL: "◐", DONE: "✓"}
FLASH = timedelta(minutes=12)
COL_X, COL_GAP, TILE_Y, TILES_END = 24, 6, 142, 656
PANEL_X, PANEL_W = 826, 430
COL_W = (PANEL_X - 22 - COL_X - COL_GAP * (len(COLUMNS) - 1)) / len(COLUMNS)
# Tiles shrink so the longest column still ends above the legend.
TILE_PITCH = min(45.0, (TILES_END - TILE_Y) / max(len(items) for _, items in COLUMNS))
TILE_H = TILE_PITCH - 5
LABEL_PT = min(15.5, TILE_H * 0.62)
# libetonyek facts in the order they were first measured, in two columns.
FACTS = sorted(LIBETONYEK, key=lambda s: t(s[2][0][0]))
FACT_ROWS = (len(FACTS) + 1) // 2
FACT_W = (PANEL_W - 16) / 2


def state_at(steps: list[tuple[str, str]], now: datetime) -> tuple[str | None, datetime | None]:
    seen = [(state, t(when)) for when, state in steps if t(when) <= now]
    return seen[-1] if seen else (None, None)


def text(ax, x, y, s, size, **kw):
    kw.setdefault("color", INK)
    kw.setdefault("va", "center")
    return ax.text(x, y, s, fontsize=size, **kw)


def fit(ax, label, xy, width, size, **kw):
    """A label shrunk (down to `smallest=` pt, default 10) until it fits `width` px."""
    smallest = kw.pop("smallest", 10.0)
    renderer = ax.figure.canvas.get_renderer()
    item = text(ax, *xy, label, size, **kw)
    while size > smallest and item.get_window_extent(renderer).width > width:
        size -= 0.5
        item.set_fontsize(size)
    return item


def tile(ax, xy, label, step, now):
    (x0, y), (state, since) = xy, step
    ax.add_patch(Rectangle((x0, y), COL_W, TILE_H, facecolor=FILL[state], edgecolor="none"))
    if since is not None and now - since < FLASH:
        fade = 1 - (now - since) / FLASH
        glow = "#56b4e9" if state == DONE else "#f0e442"
        ax.add_patch(
            Rectangle((x0 - 2, y - 2), COL_W + 4, TILE_H + 4, fill=False, edgecolor=glow, linewidth=1 + 4 * fade)
        )
        ax.add_patch(Rectangle((x0, y), COL_W, TILE_H, facecolor="#ffffff", alpha=0.45 * fade, edgecolor="none"))
    glyph_kw = {"color": TEXT[state], "fontfamily": "DejaVu Sans", "fontweight": "bold"}
    text(ax, x0 + 5, y + TILE_H / 2, GLYPH[state], LABEL_PT - 1, **glyph_kw)
    width = COL_W - LABEL_PT * 1.6 - 4
    fit(ax, label, (x0 + LABEL_PT * 1.6, y + TILE_H / 2 + 1), width, LABEL_PT, color=TEXT[state], fontfamily=NARROW)


def legend(ax):
    x0 = COL_X
    for state, name in ((None, "not started"), (PARTIAL, "partial"), (DONE, "done")):
        ax.add_patch(Rectangle((x0, 672), 24, 22, facecolor=FILL[state], edgecolor="none"))
        text(ax, x0 + 5, 683, GLYPH[state], 13, color=TEXT[state], fontfamily="DejaVu Sans", fontweight="bold")
        item = text(ax, x0 + 30, 684, name, 14, color=MUTED)
        x0 += 30 + item.get_window_extent(ax.figure.canvas.get_renderer()).width + 20


def checklist(ax, now):
    for i, (title, items) in enumerate(COLUMNS):
        x0 = COL_X + i * (COL_W + COL_GAP)
        fit(ax, title, (x0, 126), COL_W, 15, smallest=11, fontweight="bold")
        for j, (label, steps) in enumerate(items):
            tile(ax, (x0, TILE_Y + j * TILE_PITCH), label, state_at(steps, now), now)


def count_at(name, now):
    seen = [(m, of) for when, m, of in COUNTS[name] if t(when) <= now]
    return seen[-1] if seen else None


def bar(ax, xy, width, value, height):
    ax.add_patch(Rectangle(xy, width, height, facecolor="#f1f3f5", edgecolor="none"))
    if value is not None:
        ax.add_patch(Rectangle(xy, width * value / 100, height, facecolor=BAR, edgecolor="none"))


def facts(ax, now):
    text(ax, PANEL_X, 126, "Same as libetonyek (public files)", 15, fontweight="bold")
    for k, (name, _, _, _) in enumerate(FACTS):
        x0 = PANEL_X + (k // FACT_ROWS) * (FACT_W + 16)
        y, seen = 150 + (k % FACT_ROWS) * 22, count_at(name, now)
        colour = INK if seen else FAINT
        fit(ax, name, (x0, y), FACT_W - 62, 12.5, color=colour, fontfamily=NARROW)
        value = f"{seen[0]}/{seen[1]}" if seen else "not yet"
        weight = "bold" if seen else "normal"
        text(ax, x0 + FACT_W, y, value, 12.5, color=colour, ha="right", fontweight=weight, fontfamily=NARROW)
        bar(ax, (x0, y + 9), FACT_W, seen[0] / seen[1] * 100 if seen else None, 2.5)


def gauge(ax, y, label, sub, seen):
    text(ax, PANEL_X, y, label, 14, color=INK if seen else FAINT, fontfamily=NARROW)
    bar(ax, (PANEL_X, y + 11), PANEL_W, seen[0] / seen[1] * 100 if seen else None, 20)
    if seen:
        text(ax, PANEL_X + 6, y + 21, sub, 13, color="#ffffff", fontfamily=NARROW)
        text(ax, PANEL_X + PANEL_W, y, f"{seen[0]:,} of {seen[1]:,} close", 14, ha="right", fontweight="bold")
    else:
        text(ax, PANEL_X + 6, y + 21, f"{sub}: not yet", 13, color=FAINT, fontfamily=NARROW)


def thumbnails(ax, now):
    top = 150 + FACT_ROWS * 22 + 6
    text(ax, PANEL_X, top, "Close to Keynote's own thumbnails", 15, fontweight="bold")
    seen = count_at(THUMBNAILS[0][0], now)
    gauge(ax, top + 26, "Public test set", f"{seen[1] if seen else 689} slides", seen)
    jump, seen = JUMPS[0], None
    if now >= t(jump["at"]):  # measured before and after the fix: slide from one to the other
        k = min(1.0, (now - t(jump["at"])) / timedelta(minutes=8))
        seen = (round(jump["before"] + (jump["after"] - jump["before"]) * k), jump["of"])
    gauge(ax, top + 76, "One private deck (Display P3 fix)", "85 slides", seen)
    for i, (name, latest, points, _) in enumerate(DECK_SETS):
        closes = [close for when, close in points if t(when) <= now]
        done = (closes[-1], latest["slides"]) if closes else None
        gauge(ax, top + 126 + 50 * i, name, f"{latest['slides']:,} slides", done)


def header(ax, now, start, end):
    text(ax, 24, 30, now.strftime("%a %d %b, UTC"), 15, color=MUTED)
    text(ax, 24, 72, now.strftime("%H:%M"), 42, fontweight="bold")
    seen = [(s, c) for s, c in CAPTIONS if t(s) <= now]
    if NIGHT[0] <= now < NIGHT[1]:
        text(ax, 220, 30, f"night, {NIGHT[0]:%H:%M}-{NIGHT[1]:%H:%M}", 15, color=MUTED)
        text(ax, 220, 70, "no commits overnight", 24, color=MUTED)
    elif seen:
        when, caption = seen[-1]
        text(ax, 220, 30, f"latest commit, {t(when):%a} {when[6:]}", 15, color=MUTED)
        fit(ax, caption, (220, 70), 800, 24, smallest=14)
    else:
        text(ax, 220, 70, "an empty repository", 24, color=MUTED)
    tiles = [state_at(steps, now)[0] for _, items in COLUMNS for _, steps in items]
    text(ax, 1256, 30, "capabilities", 15, color=MUTED, ha="right")
    text(ax, 1256, 70, f"{tiles.count(DONE)} of {len(tiles)} green", 24, ha="right", fontweight="bold")
    span = x(end) - x(start)  # the night is narrow here too
    pos = 1232 * min(1.0, max(0.0, x(now) - x(start)) / span)
    ax.add_patch(Rectangle((24, 98), 1232, 6, facecolor="#e9ecef", edgecolor="none"))
    ax.add_patch(Rectangle((24, 98), pos, 6, facecolor=BAR, edgecolor="none"))


def banner(ax, title, sub):
    """The end title in place of the header, so the final board stays visible below it."""
    ax.add_patch(Rectangle((0, 0), 1280, 110, facecolor=BG, edgecolor="none", zorder=10))
    text(ax, 640, 46, title, 34, ha="center", fontweight="bold", zorder=11)
    text(ax, 640, 88, sub, 17, ha="center", color="#495057", zorder=11)


def frame(fig, now, timeline, overlay=None):
    """Clear `fig` and draw the state at `now`; `overlay` = (title, subtitle) for the end banner."""
    fig.clear()
    ax = fig.add_axes((0, 0, 1, 1))
    ax.set_xlim(0, 1280)
    ax.set_ylim(720, 0)
    ax.axis("off")
    header(ax, now, *timeline)
    checklist(ax, now)
    legend(ax)
    facts(ax, now)
    thumbnails(ax, now)
    if overlay:
        banner(ax, *overlay)

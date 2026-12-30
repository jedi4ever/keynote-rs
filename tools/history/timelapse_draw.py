"""Draw one timelapse frame (1280 x 720 px) for tools/history/timelapse.py.

Coordinates are pixels from the top left. Colours are colour-blind safe (Okabe-Ito bluish
green and orange), and every state also has its own glyph.
"""

from datetime import datetime, timedelta

import matplotlib as mpl
from capabilities import CAPTIONS, COLUMNS, DONE, PARTIAL
from data import COUNTS, JUMPS, LIBETONYEK, PRIVATE, PRIVATE_POINTS, THUMBNAILS, t
from matplotlib.patches import Rectangle

mpl.rcParams["font.family"] = ["Liberation Sans", "DejaVu Sans"]
NARROW = ["Liberation Sans Narrow", "DejaVu Sans"]
INK, MUTED, FAINT, BG, BAR = "#212529", "#6c757d", "#adb5bd", "#ffffff", "#0072b2"
FILL = {None: "#e9ecef", PARTIAL: "#e69f00", DONE: "#009e73"}
TEXT = {None: "#5c636a", PARTIAL: "#2b1d00", DONE: "#ffffff"}
GLYPH = {None: "○", PARTIAL: "◐", DONE: "✓"}
FLASH = timedelta(minutes=12)
COL_X, COL_W, COL_GAP, TILE_Y = 24, 178, 8, 148
# Tiles shrink so the longest column still ends above the legend.
TILE_PITCH = min(45.0, 508 / max(len(items) for _, items in COLUMNS))
TILE_H = TILE_PITCH - 6
PANEL_X, PANEL_W = 800, 456
# libetonyek facts in the order they were first measured.
FACTS = sorted(LIBETONYEK, key=lambda s: t(s[2][0][0]))


def state_at(steps: list[tuple[str, str]], now: datetime) -> tuple[str | None, datetime | None]:
    seen = [(state, t(when)) for when, state in steps if t(when) <= now]
    return seen[-1] if seen else (None, None)


def text(ax, x, y, s, size, **kw):
    kw.setdefault("color", INK)
    kw.setdefault("va", "center")
    return ax.text(x, y, s, fontsize=size, **kw)


def fit(ax, label, xy, width, size, **kw):
    """A label shrunk (down to 14 pt) until it fits `width` px."""
    renderer = ax.figure.canvas.get_renderer()
    item = text(ax, *xy, label, size, **kw)
    while size > 14 and item.get_window_extent(renderer).width > width:
        size -= 0.5
        item.set_fontsize(size)
    return item


def tile(ax, xy, label, step, now):
    (x, y), (state, since) = xy, step
    ax.add_patch(Rectangle((x, y), COL_W, TILE_H, facecolor=FILL[state], edgecolor="none"))
    if since is not None and now - since < FLASH:
        fade = 1 - (now - since) / FLASH
        glow = "#56b4e9" if state == DONE else "#f0e442"
        ax.add_patch(
            Rectangle((x - 2, y - 2), COL_W + 4, TILE_H + 4, fill=False, edgecolor=glow, linewidth=1 + 5 * fade)
        )
        ax.add_patch(Rectangle((x, y), COL_W, TILE_H, facecolor="#ffffff", alpha=0.45 * fade, edgecolor="none"))
    text(ax, x + 7, y + TILE_H / 2, GLYPH[state], 15, color=TEXT[state], fontfamily="DejaVu Sans", fontweight="bold")
    fit(ax, label, (x + 28, y + TILE_H / 2 + 1), COL_W - 32, 15.5, color=TEXT[state], fontfamily=NARROW)


def legend(ax):
    x = COL_X
    for state, name in ((None, "not started"), (PARTIAL, "partial"), (DONE, "done")):
        ax.add_patch(Rectangle((x, 668), 26, 24, facecolor=FILL[state], edgecolor="none"))
        text(ax, x + 5, 680, GLYPH[state], 14, color=TEXT[state], fontfamily="DejaVu Sans", fontweight="bold")
        item = text(ax, x + 32, 681, name, 15, color=MUTED)
        x += 32 + item.get_window_extent(ax.figure.canvas.get_renderer()).width + 22


def checklist(ax, now):
    for i, (title, items) in enumerate(COLUMNS):
        x = COL_X + i * (COL_W + COL_GAP)
        text(ax, x, 126, title, 16, fontweight="bold")
        for j, (label, steps) in enumerate(items):
            tile(ax, (x, TILE_Y + j * TILE_PITCH), label, state_at(steps, now), now)


def count_at(name, now):
    seen = [(m, of) for when, m, of in COUNTS[name] if t(when) <= now]
    return seen[-1] if seen else None


def bar(ax, y, value, height=8):
    ax.add_patch(Rectangle((PANEL_X, y), PANEL_W, height, facecolor="#f1f3f5", edgecolor="none"))
    if value is not None:
        ax.add_patch(Rectangle((PANEL_X, y), PANEL_W * value / 100, height, facecolor=BAR, edgecolor="none"))


def facts(ax, now):
    text(ax, PANEL_X, 126, "Same as libetonyek (public files)", 16, fontweight="bold")
    for k, (name, _, _, _) in enumerate(FACTS):
        y, seen = 150 + k * 26, count_at(name, now)
        colour = INK if seen else FAINT
        text(ax, PANEL_X, y, name, 15, color=colour, fontfamily=NARROW)
        value = f"{seen[0]}/{seen[1]}" if seen else "not yet"
        text(ax, PANEL_X + PANEL_W, y, value, 15, color=colour, ha="right", fontweight="bold" if seen else "normal")
        bar(ax, y + 11, seen[0] / seen[1] * 100 if seen else None, height=3)


def gauge(ax, y, label, sub, seen):
    text(ax, PANEL_X, y, label, 15, color=INK if seen else FAINT, fontfamily=NARROW)
    bar(ax, y + 12, seen[0] / seen[1] * 100 if seen else None, height=22)
    if seen:
        text(ax, PANEL_X + 7, y + 23, sub, 14, color="#ffffff", fontfamily=NARROW)
        text(ax, PANEL_X + PANEL_W, y, f"{seen[0]:,} of {seen[1]:,} close", 15, ha="right", fontweight="bold")
    else:
        text(ax, PANEL_X + 7, y + 23, f"{sub}: not yet", 14, color=FAINT, fontfamily=NARROW)


def thumbnails(ax, now):
    text(ax, PANEL_X, 466, "Close to Keynote's own thumbnails", 16, fontweight="bold")
    gauge(ax, 496, "Public test set", "689 slides", count_at(THUMBNAILS[0][0], now))
    jump = JUMPS[0]
    seen = None
    if now >= t(jump["at"]):  # measured before and after the fix: slide from one to the other
        k = min(1.0, (now - t(jump["at"])) / timedelta(minutes=8))
        seen = (round(jump["before"] + (jump["after"] - jump["before"]) * k), jump["of"])
    gauge(ax, 556, "One private deck (Display P3 fix)", "85 slides", seen)
    seen = [close for when, close in PRIVATE_POINTS if t(when) <= now]
    done = (seen[-1], PRIVATE["slides"]) if seen else None
    gauge(ax, 616, f"Private set ({PRIVATE['decks']} decks)", f"{PRIVATE['slides']:,} slides", done)


def header(ax, now, start, end):
    text(ax, 24, 30, now.strftime("%a %d %b, UTC"), 15, color=MUTED)
    text(ax, 24, 72, now.strftime("%H:%M"), 42, fontweight="bold")
    seen = [(s, c) for s, c in CAPTIONS if t(s) <= now]
    if seen:
        when, caption = seen[-1]
        text(ax, 220, 30, f"latest commit, {when[6:]}", 15, color=MUTED)
        fit(ax, caption, (220, 70), 800, 24)
    else:
        text(ax, 220, 70, "an empty repository", 24, color=MUTED)
    tiles = [state_at(steps, now)[0] for _, items in COLUMNS for _, steps in items]
    text(ax, 1256, 30, "capabilities", 15, color=MUTED, ha="right")
    text(ax, 1256, 70, f"{tiles.count(DONE)} of {len(tiles)} green", 24, ha="right", fontweight="bold")
    span = (end - start).total_seconds()
    pos = 1232 * min(1.0, (now - start).total_seconds() / span)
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

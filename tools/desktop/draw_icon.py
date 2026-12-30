#!/usr/bin/env python3
"""Draws the desktop app's source icon (desktop/icons/icon-source.png, 1024 x 1024).

Usage: uv run --with pillow tools/desktop/draw_icon.py [OUT.png]
Then: cd desktop && npx @tauri-apps/cli@2.13.1 icon icons/icon-source.png (docs/desktop.md).

Our own artwork, no Apple artwork: a rounded dark tile with a presentation screen on a
stand, a title bar and three bullet lines on the slide, and a play triangle.
"""

import sys
from pathlib import Path

from PIL import Image, ImageDraw

SIZE = 1024
SCALE = 4  # draw large, then downsample for smooth edges
TILE = (29, 29, 31)
SCREEN = (244, 244, 246)
ACCENT = (10, 132, 255)
INK = (88, 88, 96)
STAND = (160, 160, 168)


def draw() -> Image.Image:
    n = SIZE * SCALE
    image = Image.new("RGBA", (n, n), (0, 0, 0, 0))
    pen = ImageDraw.Draw(image)

    def box(x0: float, y0: float, x1: float, y1: float) -> list[int]:
        return [round(v * n) for v in (x0, y0, x1, y1)]

    def shape(points: list[tuple[float, float]], fill: tuple[int, int, int]) -> None:
        pen.polygon([(round(x * n), round(y * n)) for x, y in points], fill=fill)

    pen.rounded_rectangle(box(0.06, 0.06, 0.94, 0.94), radius=round(0.2 * n), fill=TILE)
    # The stand: a pole and two feet below the screen.
    pen.rectangle(box(0.485, 0.66, 0.515, 0.8), fill=STAND)
    shape([(0.5, 0.76), (0.33, 0.85), (0.36, 0.87), (0.5, 0.8)], STAND)
    shape([(0.5, 0.76), (0.67, 0.85), (0.64, 0.87), (0.5, 0.8)], STAND)
    # The screen with one slide on it.
    pen.rounded_rectangle(box(0.17, 0.22, 0.83, 0.67), radius=round(0.025 * n), fill=SCREEN)
    pen.rectangle(box(0.24, 0.29, 0.62, 0.34), fill=ACCENT)
    for i, width in enumerate((0.42, 0.36, 0.3)):
        y = 0.41 + i * 0.07
        pen.ellipse(box(0.24, y, 0.27, y + 0.03), fill=INK)
        pen.rectangle(box(0.3, y + 0.005, 0.3 + width * 0.8, y + 0.025), fill=INK)
    shape([(0.66, 0.41), (0.66, 0.57), (0.77, 0.49)], ACCENT)
    return image.resize((SIZE, SIZE), Image.Resampling.LANCZOS)


def main() -> None:
    out = Path(sys.argv[1] if len(sys.argv) > 1 else "desktop/icons/icon-source.png")
    draw().save(out)
    print(f"{out}: {SIZE} x {SIZE}")


if __name__ == "__main__":
    main()

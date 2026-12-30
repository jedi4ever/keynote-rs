#!/usr/bin/env python3
"""Fails when a tracked source file is longer than MAX_LINES.

Usage: scripts/check_file_size.py [files...]   (default: every tracked file)
Small files keep each module about one thing (see AGENTS.md).
"""

import subprocess
import sys
from pathlib import Path

MAX_LINES = 200
CHECKED_SUFFIXES = {".rs", ".py", ".sh"}


def oversized(paths: list[Path]) -> list[tuple[Path, int]]:
    found = []
    for path in paths:
        if path.suffix not in CHECKED_SUFFIXES or not path.is_file():
            continue
        lines = len(path.read_text(errors="replace").splitlines())
        if lines > MAX_LINES:
            found.append((path, lines))
    return found


def tracked_files() -> list[Path]:
    out = subprocess.run(["git", "ls-files"], capture_output=True, text=True, check=True).stdout
    return [Path(line) for line in out.splitlines()]


def main() -> int:
    paths = [Path(arg) for arg in sys.argv[1:]] or tracked_files()
    problems = oversized(paths)
    for path, lines in problems:
        print(f"{path}: {lines} lines (limit {MAX_LINES}); split it into smaller modules")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())

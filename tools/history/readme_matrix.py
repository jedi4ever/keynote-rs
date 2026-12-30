"""Write the timelapse's capability checklist into README.md as a table (or check it is current).

Usage: python3 tools/history/readme_matrix.py [--check] [README.md]

The table sits between the `<!-- capabilities:start -->` and `<!-- capabilities:end -->`
markers. Its source is docs/history/capabilities.toml, the same list the timelapse draws, so
the README and the video show the same state (the final state of each capability).
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from capabilities import COLUMNS, DONE  # noqa: E402

START, END = "<!-- capabilities:start -->", "<!-- capabilities:end -->"
MARK = {DONE: "✅", "partial": "🟡"}


def table() -> str:
    """The capability table in GitHub Markdown, one column per group."""
    finals = [[(label, steps[-1][1]) for label, steps in items] for _, items in COLUMNS]
    flat = [state for column in finals for _, state in column]
    lines = [
        f"{flat.count(DONE)} of {len(flat)} capabilities done "
        f"(✅ done, 🟡 partial; the same list as the [timelapse](docs/HISTORY.md), from "
        f"[docs/history/capabilities.toml](docs/history/capabilities.toml)).",
        "",
        "| " + " | ".join(title for title, _ in COLUMNS) + " |",
        "|" + "---|" * len(COLUMNS),
    ]
    for row in range(max(len(column) for column in finals)):
        cells = []
        for column in finals:
            label, state = column[row] if row < len(column) else ("", None)
            cells.append(f"{MARK[state]} {label}" if state else "")
        lines.append("| " + " | ".join(cells) + " |")
    return "\n".join(lines)


def main() -> int:
    args = [a for a in sys.argv[1:] if a != "--check"]
    path = Path(args[0] if args else "README.md")
    text = path.read_text(encoding="utf-8")
    head, rest = text.split(START, 1)
    _, tail = rest.split(END, 1)
    new = f"{head}{START}\n{table()}\n{END}{tail}"
    if "--check" in sys.argv:
        if new != text:
            print(f"{path}: capability table out of date; run make readme-matrix", file=sys.stderr)
            return 1
        return 0
    path.write_text(new, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())

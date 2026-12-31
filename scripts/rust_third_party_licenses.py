#!/usr/bin/env python3
"""Writes the licence texts of every crate compiled into the shipped binaries.

Usage: rust_third_party_licenses.py OUT.md [CRATE...]   (run in the workspace root)
CRATE: the workspace crates whose dependencies to list, default ROOTS (the CLI); the web
player passes keynote-wasm.
Only normal dependency edges count: dev- and build-only crates are not in the binary.
Texts come from each crate's source in the cargo registry; identical texts print once.
"""

import hashlib
import json
import re
import subprocess
import sys
from collections import defaultdict
from pathlib import Path

ROOTS = {"keynote-cli"}
FILE = re.compile(r"^(licen[cs]e|copying|notice|copyright|unlicense)", re.IGNORECASE)


def shipped_packages(meta: dict, roots: set[str]) -> list[dict]:
    by_id = {p["id"]: p for p in meta["packages"]}
    nodes = {n["id"]: n for n in meta["resolve"]["nodes"]}
    todo = [i for i, p in by_id.items() if p["name"] in roots]
    seen: set[str] = set()
    while todo:
        node = todo.pop()
        if node in seen:
            continue
        seen.add(node)
        for dep in nodes[node]["deps"]:
            if any(k["kind"] is None for k in dep["dep_kinds"]):
                todo.append(dep["pkg"])
    members = set(meta["workspace_members"])
    return sorted((by_id[i] for i in seen - members), key=lambda p: (p["name"], p["version"]))


def main() -> None:
    meta = json.loads(
        subprocess.run(
            ["cargo", "metadata", "--format-version", "1", "--locked"],
            capture_output=True,
            encoding="utf-8",
            check=True,
        ).stdout
    )
    packages = shipped_packages(meta, set(sys.argv[2:]) or ROOTS)
    texts: dict[str, str] = {}
    users: dict[str, list[str]] = defaultdict(list)
    rows, missing = [], []
    for p in packages:
        label = f"{p['name']} {p['version']}"
        root = Path(p["manifest_path"]).parent
        files = sorted(f for f in root.iterdir() if f.is_file() and FILE.match(f.name))
        rows.append(f"| {p['name']} | {p['version']} | {p.get('license') or 'see text'} |")
        if not files:
            missing.append(f"- {label}: licence `{p.get('license')}`, no licence file in the published crate")
        for f in files:
            text = f.read_text(encoding="utf-8", errors="replace").strip()
            key = hashlib.sha256(text.encode()).hexdigest()
            texts[key] = text
            users[key].append(f"{label} ({f.name})")
    out = ["# Third-party licences", "", f"{len(packages)} crates compiled in. Generated; do not edit.", ""]
    out += ["| Crate | Version | Licence |", "|---|---|---|", *rows, ""]
    if missing:
        out += ["## Crates without a licence file", "", *missing, ""]
    out += ["## Licence texts", ""]
    for key, text in texts.items():
        out += ["Used by: " + ", ".join(users[key]), "", "```text", text, "```", ""]
    Path(sys.argv[1]).write_text("\n".join(out), encoding="utf-8", newline="\n")
    print(f"{sys.argv[1]}: {len(packages)} crates, {len(texts)} texts, {len(missing)} without a file")


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
"""Smoke test for web/dist (docs/web-player.md): loads the built player in headless Chrome
and checks that a real deck's slides end up in the DOM.

Usage: scripts/web_smoke.py [--deck PATH] [--expect N] [--chrome PATH]
  PATH  a public deck (.key file or bundle folder), default the libetonyek test corpus's
        Keynote 2 images.key (`make corpus`). A folder is zipped in memory the way Finder's
        Compress does (one top-level folder), which is what readers are told to do.

Three checks, each a fresh headless Chrome with --dump-dom:
  1. http: a host page on one local origin embeds the player (served from another, with
     the documented sandbox tokens) and posts the deck's bytes (keynote:open); the player
     answers keynote:opened with the number of slide frames in its DOM.
  2. file://: the same from file:// pages (no server: the desktop-shell and offline case).
  3. ?src=http://... is refused with the https-only message.
"""

import argparse
import base64
import functools
import io
import os
import re
import select
import subprocess
import sys
import tempfile
import threading
import zipfile
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DIST = ROOT / "web" / "dist"
DEFAULT_DECK = ROOT / "corpus/libetonyek-test/testset/Keynote/2/images.key"
HOLD_SECONDS = 30
SANDBOX = "allow-scripts allow-same-origin allow-downloads allow-popups allow-popups-to-escape-sandbox"
HOST = """<!doctype html><meta charset="utf-8"><title>host</title>
<p id="result">waiting</p>
<iframe id="player" src="{player}" sandbox="{sandbox}" allow="fullscreen" width="900" height="600"></iframe>
<script src="deck.js"></script>
<script>
const frame = document.getElementById("player");
const result = document.getElementById("result");
// Virtual time stands still while a request is pending: hold one until the player answers,
// so compiling the module (real time) cannot outlast the time budget.
const hold = new AbortController();
fetch("{hold}", {{ mode: "no-cors", signal: hold.signal }}).catch(() => {{}});
addEventListener("message", (event) => {{
  if (event.source !== frame.contentWindow) return;
  const data = event.data;
  if (data.type === "keynote:ready") {{
    const bytes = Uint8Array.from(atob(DECK), (c) => c.charCodeAt(0)).buffer;
    frame.contentWindow.postMessage({{ type: "keynote:open", name: "deck.key", bytes }}, "*", [bytes]);
  }} else {{
    result.textContent = data.type + " slides=" + data.slides;
    hold.abort();
  }}
}});
</script>"""


def deck_bytes(path: Path) -> bytes:
    if path.is_file():
        return path.read_bytes()
    buffer = io.BytesIO()
    with zipfile.ZipFile(buffer, "w", zipfile.ZIP_DEFLATED) as archive:
        for file in sorted(p for p in path.rglob("*") if p.is_file()):
            archive.write(file, f"{path.name}/{file.relative_to(path).as_posix()}")
    return buffer.getvalue()


def serve(folder: Path) -> ThreadingHTTPServer:
    handler = functools.partial(QuietHandler, directory=str(folder))
    server = ThreadingHTTPServer(("127.0.0.1", 0), handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return server


class QuietHandler(SimpleHTTPRequestHandler):
    def do_GET(self) -> None:
        if self.path == "/hold":  # answered late, or dropped when the page aborts: see HOST
            select.select([self.connection], [], [], HOLD_SECONDS)
            self.close_connection = True
        else:
            super().do_GET()

    def log_message(self, format: str, *args: object) -> None:  # noqa: A002 (the base's name)
        pass


def dump_dom(chrome: str, url: str, profile: Path) -> str:
    """The DOM after the page settled; the page's console lines go to stderr on failure."""
    command = [
        chrome,
        "--headless=new",
        "--no-sandbox",
        "--disable-gpu",
        "--no-first-run",
        f"--user-data-dir={profile}",
        "--virtual-time-budget=20000",
        "--enable-logging=stderr",
        "--v=0",
        "--dump-dom",
        url,
    ]
    # Chrome's own temp folders go inside the profile folder, which is removed with the run.
    profile.mkdir(parents=True, exist_ok=True)
    env = {**os.environ, "TMPDIR": str(profile)}
    done = subprocess.run(command, capture_output=True, text=True, timeout=120, check=False, env=env)
    CONSOLE.extend(line for line in done.stderr.splitlines() if "CONSOLE" in line)
    return done.stdout


CONSOLE: list[str] = []


def result_of(dom: str) -> str:
    match = re.search(r'<p id="result">([^<]*)</p>', dom)
    return match.group(1) if match else "no result"


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--deck", type=Path, default=DEFAULT_DECK)
    parser.add_argument("--expect", type=int, default=None, help="slide count to require")
    parser.add_argument("--chrome", default="google-chrome")
    args = parser.parse_args()
    if not (DIST / "index.html").is_file():
        sys.exit("web/dist is missing: run scripts/build-web.sh first")
    if not args.deck.exists():
        sys.exit(f"{args.deck} is missing (make corpus fetches the public corpus)")
    deck = base64.b64encode(deck_bytes(args.deck)).decode()
    failures = []
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        host = work / "host"
        host.mkdir()
        (host / "deck.js").write_text(f'const DECK = "{deck}";\n')
        player_server = serve(DIST)
        host_server = serve(host)
        player = f"http://127.0.0.1:{player_server.server_port}/"
        hold = f"http://127.0.0.1:{host_server.server_port}/hold"
        runs = [
            ("http", f"http://127.0.0.1:{host_server.server_port}/http.html", f"{player}?embed=1"),
            ("file://", (host / "file.html").as_uri(), (DIST / "index.html").as_uri() + "?embed=1"),
        ]
        for name, url, frame in runs:
            page = "http.html" if name == "http" else "file.html"
            (host / page).write_text(HOST.format(player=frame, sandbox=SANDBOX, hold=hold))
            outcome = result_of(dump_dom(args.chrome, url, work / f"profile-{len(failures)}-{page}"))
            print(f"{name}: {outcome}")
            slides = re.fullmatch(r"keynote:opened slides=(\d+)", outcome)
            if not slides or int(slides.group(1)) == 0:
                failures.append(f"{name}: {outcome}")
            elif args.expect is not None and int(slides.group(1)) != args.expect:
                failures.append(f"{name}: {slides.group(1)} slides, expected {args.expect}")
        refused = dump_dom(args.chrome, f"{player}?src=http%3A%2F%2Fexample.com%2Fa.key", work / "profile-src")
        ok = "src must be an https:// URL (not http:)" in refused
        print(f"?src=http: {'refused' if ok else 'NOT refused'}")
        if not ok:
            failures.append("?src=http:// was not refused")
        player_server.shutdown()
        host_server.shutdown()
    if failures:
        print("\n".join(CONSOLE), file=sys.stderr)
    for failure in failures:
        print(f"FAIL {failure}", file=sys.stderr)
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())

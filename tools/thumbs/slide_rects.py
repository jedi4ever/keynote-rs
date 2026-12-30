"""Measured positions (slide coordinates) of a rendered slide's text boxes and shapes, numbers
only. Usage: slide_rects.py KN DECK SLIDE WORKDIR [CHROME]"""

import json
import pathlib
import re
import subprocess
import sys
import tempfile

kn, deck, number, work = sys.argv[1:5]
chrome = sys.argv[5] if len(sys.argv) > 5 else "google-chrome"
probe = """<script>addEventListener('load',()=>setTimeout(()=>{const s=document.querySelector('.slide');
const r0=s.getBoundingClientRect(),k=r0.width/parseFloat(s.style.width);const q=e=>{const r=e.getBoundingClientRect();
return [Math.round((r.left-r0.left)/k),Math.round((r.top-r0.top)/k),Math.round(r.width/k),Math.round(r.height/k)]};
const out={boxes:[...s.querySelectorAll('.box')].map(b=>({cls:b.className,box:q(b),text:q(b.firstElementChild)})),
shapes:[...s.querySelectorAll('.shape')].map(q)};const pre=document.createElement('pre');pre.id='rects';
pre.textContent=JSON.stringify(out);document.body.appendChild(pre)},500))</script>"""
with tempfile.TemporaryDirectory(dir=work) as out:
    subprocess.run([kn, "html", "--slides", number, "-o", out, deck], capture_output=True, check=True)
    page = pathlib.Path(out, "index.html")
    page.write_text(page.read_text().replace("</body>", probe + "</body>"))
    dom = subprocess.run(
        [
            chrome,
            "--headless=new",
            "--no-sandbox",
            "--disable-gpu",
            f"--user-data-dir={out}/p",
            "--window-size=1920,1200",
            "--virtual-time-budget=4000",
            "--dump-dom",
            page.as_uri(),
        ],
        capture_output=True,
        text=True,
        check=False,
    ).stdout
m = re.search(r'<pre id="rects">(.*?)</pre>', dom, re.S)
data = json.loads(m.group(1).replace("&quot;", '"')) if m else {}
for b in data.get("boxes", []):
    print("box", b["cls"], "box", b["box"], "text", b["text"])
for s in data.get("shapes", []):
    print("shape", s)

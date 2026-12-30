"""Which elements of a print page stick out of the page width (class names and numbers only).
Usage: overflow_probe.py KN DECK SLIDES WORKDIR   (SLIDES like 31-45)"""

import pathlib
import re
import subprocess
import sys
import tempfile

PROBE = """<script>addEventListener('load',()=>{const w=document.documentElement.clientWidth;
const out=[];for(const e of document.querySelectorAll('body *')){const r=e.getBoundingClientRect();
if(r.right>w+2||r.left<-2){let p=e,inSlide=false,clip='';while(p&&p!==document.body){
if(p.classList.contains('slide'))inSlide=true;p=p.parentElement}
const f=e.closest('.frame');
const where=inSlide?'in-slide':'outside';
out.push([e.tagName,e.className,Math.round(r.left),Math.round(r.right),where,f?f.id:'-'].join(' '))}}
const d=document.createElement('pre');d.id='probe';const root=document.documentElement;
const head='client '+w+' scroll '+root.scrollWidth+' body '+document.body.scrollWidth;
d.textContent=head+'\\n'+out.join('\\n');
document.body.append(d)})</script>"""

kn, deck, slides, work = sys.argv[1:5]
with tempfile.TemporaryDirectory(dir=work) as out:
    subprocess.run([kn, "html", "--print", "--slides", slides, "-o", out, deck], capture_output=True, check=True)
    page = pathlib.Path(out, "print.html")
    page.write_text(page.read_text().replace("</body>", PROBE + "</body>"))
    chrome = ["google-chrome", "--headless=new", "--no-sandbox", "--disable-gpu", "--window-size=1920,1080"]
    chrome += [f"--user-data-dir={out}/profile", "--virtual-time-budget=8000", "--dump-dom", page.as_uri()]
    dom = subprocess.run(chrome, capture_output=True, text=True, timeout=300, check=False).stdout
    found = re.search(r'<pre id="probe">(.*?)</pre>', dom, re.S)
    lines = (found.group(1) if found else "no probe output").split("\n")
    print(lines[0])
    counts = {}
    for line in lines[1:]:
        tag, *rest = line.split(" ")
        key = " ".join([tag, *rest[:-4], rest[-2]])
        counts.setdefault(key, []).append(rest[-4:-2] + rest[-1:])
    for key, items in sorted(counts.items(), key=lambda kv: -len(kv[1])):
        print(len(items), key, items[:3])

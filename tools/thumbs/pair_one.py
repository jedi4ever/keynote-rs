"""One slide side by side: ours (left) and Keynote's thumbnail (right), four times thumbnail
size. Usage: pair_one.py KN DECK SLIDE OUT.png [WORKDIR]"""

import argparse
import pathlib
import shutil
import subprocess
import tempfile

import printing
import stats
from PIL import Image


def main():
    parser = argparse.ArgumentParser()
    for name in ("kn", "deck", "slide", "out"):
        parser.add_argument(name)
    parser.add_argument("work", nargs="?")
    args = parser.parse_args()
    args.chrome, args.count = "google-chrome", 0
    work = pathlib.Path(args.work or tempfile.mkdtemp())
    out = work / "one"
    shutil.rmtree(out, ignore_errors=True)
    command = [args.kn, "html", "--print", "--thumbnails", "--slides", args.slide, "-o", str(out), args.deck]
    subprocess.run(command, capture_output=True, check=True)
    page = printing.print_pdf(out / "print.html", args, work)[0]
    thumb = next((out / "thumbnails").glob(f"{args.slide}.*"))
    theirs = stats.to_srgb(Image.open(thumb))
    ours = page.resize(theirs.size, Image.Resampling.LANCZOS)
    pair = Image.new("RGB", (theirs.width * 2 + 4, theirs.height), "red")
    pair.paste(ours, (0, 0))
    pair.paste(theirs, (theirs.width + 4, 0))
    pair.resize((pair.width * 4, pair.height * 4)).save(args.out)
    print("blurred", round(stats.blurred(ours, theirs), 2))
    if not args.work:
        shutil.rmtree(work, ignore_errors=True)


if __name__ == "__main__":
    main()

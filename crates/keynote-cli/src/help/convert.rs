//! Help for the commands that convert: `html`, `movie`, `serve`.

use super::{CommandHelp, FILE};

pub(crate) const HTML: CommandHelp = CommandHelp {
    name: "html",
    summary: "Every slide as an HTML page, with its pictures and movies",
    usage: &[
        "html [-o DIR] [--slides LIST] [--print] [--thumbnails] FILE",
        "html --single-file [-o FILE.html] [--slides LIST] FILE",
    ],
    about: "Writes DIR/index.html with every slide scaled to fit the browser window: text with\n\
its fonts, sizes, colours and alignment at its stored position, tables, pictures\n\
(cropped as in Keynote) and movies (playable, with their poster), and copies the\n\
pictures and movies used into DIR/media/. Arrow keys move between slides, P presents.\n\
The browser wraps the text, so line breaks can differ from Keynote's.\n\n\
For a PDF: `--print` also writes DIR/print.html, one slide per page at the slide's\n\
size; open it in a browser and choose Print -> Save as PDF.\n\n\
With `--single-file` it writes one HTML file instead of a folder: every picture and\n\
movie inlined as a data: URI and the viewer script inlined, so the file can be mailed\n\
or opened anywhere. Nothing is cut; a warning goes to standard error above 50 MB.",
    arguments: &[FILE],
    options: &[
        (
            "-o, --output DIR",
            "Where to write (default: FILE with the extension .html; with\n\
--single-file the file FILE.html)",
        ),
        (
            "--slides LIST",
            "Only these slides, e.g. 1-3,7 or 10- (default: all)",
        ),
        (
            "--print",
            "Also write DIR/print.html: one slide per page at slide size, for\n\
Print -> Save as PDF in a browser (default: off)",
        ),
        (
            "--thumbnails",
            "Also write Keynote's own thumbnail of each slide as\n\
DIR/thumbnails/N.jpg (default: off)",
        ),
        (
            "--single-file",
            "Write one self-contained HTML file instead of a folder (default: off;\n\
not with --print or --thumbnails)",
        ),
    ],
    output: "DIR/index.html, DIR/viewer.js and DIR/media/ (and DIR/print.html, DIR/thumbnails/\n\
when asked), or with --single-file one file; a summary line on standard output.",
    examples: &[
        ("kn html talk.key", "Write talk.html/index.html and its media"),
        (
            "kn html talk.key -o talk-html --slides 1-5",
            "The first five slides into talk-html/",
        ),
        (
            "kn html --print talk.key",
            "Also talk.html/print.html, to save as PDF",
        ),
        (
            "kn html --single-file -o talk.html talk.key",
            "One self-contained file",
        ),
    ],
};

pub(crate) const MOVIE: CommandHelp = CommandHelp {
    name: "movie",
    summary: "The deck as a slideshow movie, with a chapter per slide",
    usage: &["movie [-o FILE.mov] [--seconds N] [--slides LIST] [--width PX] FILE"],
    about: "Writes a QuickTime movie (H.264) that shows each slide as a still for N seconds,\n\
with a chapter per slide named by the slide's title (else `Slide N`), so a player's\n\
chapter menu jumps between slides. Slides skipped in the show are left out.\n\n\
It needs two programs you have installed; neither is part of kn: Chrome or Chromium\n\
draws the slides (as `kn html --print` shows them) and ffmpeg writes the movie. Set\n\
KN_CHROME or KN_FFMPEG to name them, KN_CHROME_ARGS for extra browser options.\n\n\
Stills only: builds, transitions, sound and movies on slides do not play (a movie\n\
shows its poster), and slide timings stored in the deck are not used.",
    arguments: &[FILE],
    options: &[
        (
            "-o, --output FILE",
            "The movie to write (default: FILE with the extension .mov; .mp4\n\
works too)",
        ),
        (
            "--seconds N",
            "How long each slide shows, e.g. 5 or 2.5 (default: 5)",
        ),
        (
            "--slides LIST",
            "Only these slides, e.g. 1-3,7 or 10- (default: all)",
        ),
        (
            "--width PX",
            "Scale the movie to this width (default: the slide's own size)",
        ),
    ],
    output: "The movie file; a summary line on standard output.",
    examples: &[
        ("kn movie talk.key", "Write talk.mov, five seconds a slide"),
        (
            "kn movie --seconds 8 --width 1280 -o talk.mp4 talk.key",
            "Eight seconds a slide, 1280 pixels wide, as MP4",
        ),
    ],
};

pub(crate) const SERVE: CommandHelp = CommandHelp {
    name: "serve",
    summary: "A read-only web viewer for the decks in a folder",
    usage: &["serve [--addr HOST:PORT] DIR"],
    about: "Shows the .key files and bundles below DIR as a folder tree and renders a deck as\n\
one page like `kn html`, loading its pictures and movies from the deck on demand. A\n\
deck's URL is /deck/PATH#SLIDE, so a reload stays on the slide. Serves only entries\n\
the rendered slides use, and only its own script. Bind it to a private address.\n\n\
Keys: arrows, Page Up/Down, Space, Home, End move between slides; P presents (Esc\n\
leaves); B, I, N toggle the file browser, info and notes panes; H shows or hides\n\
skipped slides; G switches to a grid; T shows Keynote's thumbnail on each slide; D\n\
lays Keynote's thumbnail over the whole slide as a difference (same areas go black),\n\
pressed again as a 50% onion skin, then off. The Media view lists every picture and\n\
movie; the Markdown view shows the deck as Markdown, previewed or as source, with a\n\
download link. X exports chosen slides as a PDF (through the browser's print dialog)\n\
or an HTML zip. Click a picture to zoom.",
    arguments: &[("DIR", "The folder to browse")],
    options: &[(
        "--addr HOST:PORT",
        "Where to listen (default: 127.0.0.1:8650; port 0 picks a free one)",
    )],
    output: "Serves until interrupted; logs the bound address on standard output.",
    examples: &[
        ("kn serve ~/decks", "Browse at http://127.0.0.1:8650/"),
        ("kn serve --addr 127.0.0.1:9000 .", "Another port"),
    ],
};

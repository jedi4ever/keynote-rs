use std::io::Write;

use crate::Failure;

const OVERVIEW: &str = "\
kn - read Apple Keynote presentations (Keynote 1 to today) without Keynote

Usage: kn <command> [options] FILE

Read:
  text     The text of every slide, optionally with speaker notes
  table    Every table as tab-separated rows

Convert:
  html     Every slide as an HTML page, with its pictures and movies
  serve    A read-only web viewer for the decks in a folder

Inspect:
  info     Generation, container and contents of a presentation
  dump     List the stored objects (Keynote 6+) for format research

Other:
  version          Version and build; --check looks for a newer release
  update           Replace this kn with the latest release
  help <command>   Help for one command

Examples:
  kn text --notes talk.key
  kn html talk.key -o talk-html
  kn info talk.key
  kn dump --fields talk.key | less

Exit codes: 0 success, 1 the file could not be read, 2 wrong usage.
";

const INFO: &str = "\
kn info - generation, container and contents of a presentation

Usage: kn info FILE

FILE is a .key zip file or a .key bundle folder. Prints the generation (apxl1 =
Keynote 1, apxl2 = Keynote 2-5, iwa = Keynote 6+), how it is stored, the number of
package entries and slides (hidden ones included), and for Keynote 6+ the number of
objects and any component that could not be decoded.

Example:
  kn info talk.key
";

const TEXT: &str = "\
kn text - the text of every slide

Usage: kn text [--notes] [--comments] [--frames] [--styles] FILE

Prints `--- slide N (MASTER) ---` before each slide (hidden slides included), then the text of its
visible placeholders, text boxes and shapes in stored order: one paragraph per line, a
blank line between objects. Tables are printed by `kn table`.

Options:
  --notes      Also print the speaker notes, after a `notes:` line
  --comments   Also print comments, each after `comment:` or `comment (AUTHOR):`
  --frames     Print `[frame X Y WIDTH HEIGHT]` (points) before each object's text
  --styles     Print runs as `{FONT SIZEpt bold italic #rrggbb link URL}text`, after
               `[align A]` when the paragraph has an alignment

Example:
  kn text --notes talk.key > talk.txt
";

const HTML: &str = "\
kn html - every slide as an HTML page

Usage: kn html [-o DIR] [--slides LIST] FILE

Writes DIR/index.html with every slide scaled to fit the browser window:
text with its fonts, sizes, colours and alignment at its stored position, tables,
pictures (cropped as in Keynote) and movies (playable, with their poster), and copies
the pictures and movies used into DIR/media/. The browser wraps the text, so line
breaks can differ from Keynote's.

Options:
  -o, --output DIR   Where to write (default: FILE with the extension .html)
  --slides LIST      Only these slides, e.g. 1-3,7 (default: all)
  --print            Also write DIR/print.html: one slide per page, for printing to PDF
  --thumbnails       Also write Keynote's own thumbnail of each slide as DIR/thumbnails/N.jpg

Example:
  kn html talk.key -o talk-html
";

const SERVE: &str = "\
kn serve - a read-only web viewer for the decks in a folder

Usage: kn serve [--addr HOST:PORT] DIR

Shows the .key files and bundles below DIR as a folder tree and renders a deck as
one page like `kn html`, loading its pictures and movies from the deck on demand. A deck's
URL is /deck/PATH#SLIDE, so a reload stays on the slide. Serves only entries the rendered
slides use, and only its own script. Bind it to a private address.

Keys: arrows, Page Up/Down, Space, Home, End move between slides; P presents (Esc
leaves); B, I, N toggle the file browser, info and notes panes; H shows or hides
skipped slides; G switches to a grid; T shows Keynote's thumbnail on each slide.
The Media view lists every picture and movie; the Markdown view shows the deck as
Markdown, previewed or as source, with a download link. X exports chosen slides as a PDF (through the
browser's print dialog) or an HTML zip. Click a picture to zoom.

Options:
  --addr HOST:PORT   Where to listen (default 127.0.0.1:8650)

Example:
  kn serve --addr 127.0.0.1:8650 ~/decks
";

const TABLE: &str = "\
kn table - every table as tab-separated rows

Usage: kn table FILE

Prints `--- slide N table M (R x C) ---` before each table, then one line per row with
cells separated by tabs. Covered (merged) cells are empty; dates are UTC ISO 8601,
durations in seconds, booleans TRUE/FALSE, formulas their stored result; `?` marks a cell
this reader cannot decode yet.

Example:
  kn table talk.key > tables.tsv
";

const DUMP: &str = "\
kn dump - list the stored objects of a Keynote 6+ presentation

Usage: kn dump [--fields] [--type N] [--component NAME] FILE

Options:
  --fields          Also print every protobuf field: printable UTF-8 as a string,
                    else a value that parses as a message as an indented block,
                    else the first 32 bytes in hex
  --type N          Only objects whose first message has registry type N
  --component NAME  Only objects of this component (e.g. Index/Slide-1.iwa)

Output: one line per object: identifier, type, component, payload size, references.

Example:
  kn dump --type 2001 --fields talk.key
";

const UPDATE: &str = "\
kn update - replace this kn with a release

Usage: kn update [--check] [--force] [--version TAG]
       kn version [--check]

Finds the latest release on GitHub and, when it is newer, runs the same install.sh as a
first install with the folder of this kn as target: the download is checked against the
release's SHA256SUMS before it replaces the binary. Needs curl (or wget); for a private
repository the GitHub CLI `gh`, logged in.

Options:
  --check         Only report the installed and the latest version
  --force         Reinstall even when already up to date
  --version TAG   Install this release (e.g. v0.1.0), also an older one
";

pub(crate) fn overview(out: &mut dyn Write) -> Result<(), Failure> {
    Ok(out.write_all(OVERVIEW.as_bytes())?)
}

pub(crate) fn command(name: &str, out: &mut dyn Write) -> Result<(), Failure> {
    let text = match name {
        "info" => INFO,
        "dump" => DUMP,
        "text" => TEXT,
        "table" => TABLE,
        "html" => HTML,
        "serve" => SERVE,
        "update" | "version" => UPDATE,
        _ => return Err(Failure::Usage(format!("no help for `{name}`"))),
    };
    Ok(out.write_all(text.as_bytes())?)
}

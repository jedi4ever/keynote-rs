# `kn` command reference

<!-- Generated from the help text by `make cli-docs`; a test fails when it drifts. -->

The same text is printed by `kn --help`, `kn help <command>` and `kn <command> --help`.
Exit codes: 0 success (and help), 1 the file could not be read or written, 2 wrong usage.

A PDF: `kn html --print FILE` also writes `DIR/print.html`, one slide per page at the
slide's size; open it in a browser and choose Print -> Save as PDF.

## `kn --help`

```text
kn - read Apple Keynote presentations (Keynote 1 to today) without Keynote

Usage: kn <command> [options] FILE

Read:
  text     The text of every slide, optionally with speaker notes
  table    Every table as tab-separated rows
  media    List or extract the pictures, movies and sounds on the slides

Convert:
  html     Every slide as an HTML page, with its pictures and movies
  pdf      The deck as a PDF, one slide per page
  pptx     The deck as a PowerPoint file
  movie    The deck as a slideshow movie, with a chapter per slide
  serve    A read-only web viewer for the decks in a folder

Inspect:
  info     Generation, container and contents of a presentation
  dump     List the stored objects (Keynote 6+) for format research

Other:
  version  Version and build; --check looks for a newer release
  update   Replace this kn with the latest release
  help     Help for one command

Options:
  -h, --help           Print this help
  -V, --version        Print the version
  --password PASSWORD  Open a password-protected presentation (or set KN_PASSWORD)

Examples:
  kn text --notes talk.key        Slide text and speaker notes
  kn html talk.key -o talk-html   A folder with index.html and media/
  kn html --print talk.key        Also print.html: Print -> Save as PDF
  kn html --single-file talk.key  One talk.html with everything inlined
  kn table talk.key > tables.tsv  Every table as tab-separated rows
  kn serve ~/decks                Browse a folder at http://127.0.0.1:8650/

Run 'kn help <command>' (or 'kn <command> --help') for its options.
Exit codes: 0 success, 1 the file could not be read or written, 2 wrong usage.
```

## `kn text`

```text
kn text - The text of every slide, optionally with speaker notes

Usage: kn text [--notes] [--comments] [--frames] [--styles] FILE

Prints `--- slide N (MASTER) ---` before each slide (hidden slides included), then
the text of its visible placeholders, text boxes and shapes in stored order: one
paragraph per line, a blank line between objects. Tables are printed by `kn table`.

Arguments:
  FILE  A .key file or .key bundle folder (Keynote 1 to today)

Options:
      --notes     Also print the speaker notes, after a `notes:` line (default: off)
      --comments  Also print comments, each after `comment:` or `comment (AUTHOR, TIME,
                  on WHAT):` with what is stored (default: off)
      --frames    Print `[frame X Y WIDTH HEIGHT]` (points) before each object's and
                  comment's text (default: off)
      --styles    Print runs as `{FONT SIZEpt bold italic #rrggbb link URL}text`, after
                  `[align A]` when the paragraph has an alignment (default: off)
  -h, --help      Print this help

Output:
  UTF-8 text on standard output; nothing is written to disk.

Examples:
  kn text talk.key                     The text of every slide
  kn text --notes talk.key > talk.txt  With speaker notes, into a file
  kn text --styles talk.key            Fonts, sizes and colours of every run
```

## `kn table`

```text
kn table - Every table as tab-separated rows

Usage: kn table FILE

Prints `--- slide N table M (R x C) ---` before each table, then one line per row with
cells separated by tabs. Covered (merged) cells are empty; dates are UTC ISO 8601,
durations in seconds, booleans TRUE/FALSE, formulas their stored result; `?` marks a
cell this reader cannot decode yet.

Arguments:
  FILE  A .key file or .key bundle folder (Keynote 1 to today)

Options:
  -h, --help  Print this help

Output:
  Tab-separated text on standard output.

Examples:
  kn table talk.key > tables.tsv  Every table into one file
```

## `kn media`

```text
kn media - List or extract the pictures, movies and sounds on the slides

Usage: kn media [--slides LIST] FILE
       kn media -o DIR [--slides LIST] [--png] FILE

Without `-o`, prints one line per picture, movie or sound on each slide: slide number,
kind (picture, movie or sound), MIME type, size in bytes and the entry inside the
file, separated by tabs. With `-o DIR`, writes each stored file once into DIR under its own name, exactly
as stored. Pictures of masters, fills and movie posters are not included.

Arguments:
  FILE  A .key file or .key bundle folder (Keynote 1 to today)

Options:
  -o, --output DIR   Write the files into DIR, created if missing (default: list only)
      --slides LIST  Only these slides, e.g. `1-3,7` (default: all)
      --png          With `-o`: write TIFF pictures (pasted screenshots) and PDF pictures
                     (vector art, first page) as PNG, which browsers can show (default:
                     off, files as stored)
  -h, --help         Print this help

Output:
  A tab-separated list on standard output, or files in DIR and a one-line summary.

Examples:
  kn media talk.key                              What pictures and movies the slides hold
  kn media -o talk-media talk.key                Extract them all
  kn media -o shots --slides 3-5 --png talk.key  Pictures of slides 3 to 5, TIFFs and PDFs as PNG
```

## `kn html`

```text
kn html - Every slide as an HTML page, with its pictures and movies

Usage: kn html [-o DIR] [--slides LIST] [--print] [--thumbnails] FILE
       kn html --single-file [-o FILE.html] [--slides LIST] FILE

Writes DIR/index.html with every slide scaled to fit the browser window: text with
its fonts, sizes, colours and alignment at its stored position, tables, pictures
(cropped as in Keynote) and movies (playable, with their poster), and copies the
pictures and movies used into DIR/media/. Arrow keys move between slides, P presents.
The browser wraps the text, so line breaks can differ from Keynote's.

For a PDF: `--print` also writes DIR/print.html, one slide per page at the slide's
size; open it in a browser and choose Print -> Save as PDF.

With `--single-file` it writes one HTML file instead of a folder: every picture and
movie inlined as a data: URI and the viewer script inlined, so the file can be mailed
or opened anywhere. Nothing is cut; a warning goes to standard error above 50 MB.

Arguments:
  FILE  A .key file or .key bundle folder (Keynote 1 to today)

Options:
  -o, --output DIR   Where to write (default: FILE with the extension .html; with
                     --single-file the file FILE.html)
      --slides LIST  Only these slides, e.g. 1-3,7 or 10- (default: all)
      --print        Also write DIR/print.html: one slide per page at slide size, for
                     Print -> Save as PDF in a browser (default: off)
      --thumbnails   Also write Keynote's own thumbnail of each slide as
                     DIR/thumbnails/N.jpg (default: off)
      --single-file  Write one self-contained HTML file instead of a folder (default: off;
                     not with --print or --thumbnails)
  -h, --help         Print this help

Output:
  DIR/index.html, DIR/viewer.js and DIR/media/ (and DIR/print.html, DIR/thumbnails/
  when asked), or with --single-file one file; a summary line on standard output.

Examples:
  kn html talk.key                             Write talk.html/index.html and its media
  kn html talk.key -o talk-html --slides 1-5   The first five slides into talk-html/
  kn html --print talk.key                     Also talk.html/print.html, to save as PDF
  kn html --single-file -o talk.html talk.key  One self-contained file
```

## `kn pdf`

```text
kn pdf - The deck as a PDF, one slide per page

Usage: kn pdf [-o FILE.pdf] [--slides LIST] FILE

Writes a PDF with one slide per page at the slide's own size: what the page of
`kn html --print` shows, printed for you. Text stays text (it can be searched and
copied). Slides skipped in the show are left out.

It needs a Chrome or Chromium you have installed; it is not part of kn. Set KN_CHROME
to name the program, KN_CHROME_ARGS for extra browser options. Fonts come from this
computer, so text can wrap differently from Keynote.

Arguments:
  FILE  A .key file or .key bundle folder (Keynote 1 to today)

Options:
  -o, --output FILE  The PDF to write (default: FILE with the extension .pdf)
      --slides LIST  Only these slides, e.g. 1-3,7 or 10- (default: all)
  -h, --help         Print this help

Output:
  The PDF file; a summary line on standard output.

Examples:
  kn pdf talk.key                             Write talk.pdf
  kn pdf --slides 1-10 -o start.pdf talk.key  The first ten slides
```

## `kn pptx`

```text
kn pptx - The deck as a PowerPoint file

Usage: kn pptx [-o FILE.pptx] [--slides LIST] FILE

Writes a PowerPoint (.pptx) file with one slide per slide: text boxes (fonts, sizes,
colours, bold, italic, underline, strike-through, alignment, line spacing, indents,
bullets and numbers), shapes from their outlines (fills, lines, shadows, opacity),
pictures (cropped, faded, Instant Alpha outlines; TIFF and PDF pictures as PNG), movies
and sounds, tables, backgrounds, speaker notes and links. Every object is placed on its
slide as it is drawn, the master's objects under the slide's own; slides skipped in the
show stay in the file, hidden. Text is laid out by PowerPoint with the deck's font names,
so it can wrap differently; boxes Keynote grows with their text get an estimated height.

Not carried over, and counted on one line on standard error: builds, transitions,
charts, comments, pictures and movies not in the file, Keynote's theme pictures (grey),
text shadows, outlined text (written filled), right indents, picture bullets (written as
dots). Contact and curved shadows become drop shadows; title case is written as
capitalised text; line-end marks are shapes of their own. No masters, layouts or
placeholders are written.

Arguments:
  FILE  A .key file or .key bundle folder (Keynote 1 to today)

Options:
  -o, --output FILE  The file to write (default: FILE with the extension .pptx)
      --slides LIST  Only these slides, e.g. 1-3,7 or 10- (default: all)
  -h, --help         Print this help

Output:
  The .pptx file; a summary line on standard output, and what was not carried over
  on standard error.

Examples:
  kn pptx talk.key                              Write talk.pptx
  kn pptx --slides 1-10 -o start.pptx talk.key  The first ten slides
```

## `kn movie`

```text
kn movie - The deck as a slideshow movie, with a chapter per slide

Usage: kn movie [-o FILE.mov] [--seconds N] [--slides LIST] [--width PX] FILE

Writes a QuickTime movie (H.264) that shows each slide as a still for N seconds,
with a chapter per slide named by the slide's title (else `Slide N`), so a player's
chapter menu jumps between slides. Slides skipped in the show are left out.

It needs two programs you have installed; neither is part of kn: Chrome or Chromium
draws the slides (as `kn html --print` shows them) and ffmpeg writes the movie. Set
KN_CHROME or KN_FFMPEG to name them, KN_CHROME_ARGS for extra browser options.

Stills only: builds, transitions, sound and movies on slides do not play (a movie
shows its poster), and slide timings stored in the deck are not used.

Arguments:
  FILE  A .key file or .key bundle folder (Keynote 1 to today)

Options:
  -o, --output FILE  The movie to write (default: FILE with the extension .mov; .mp4
                     works too)
      --seconds N    How long each slide shows, e.g. 5 or 2.5 (default: 5)
      --slides LIST  Only these slides, e.g. 1-3,7 or 10- (default: all)
      --width PX     Scale the movie to this width (default: the slide's own size)
  -h, --help         Print this help

Output:
  The movie file; a summary line on standard output.

Examples:
  kn movie talk.key                                       Write talk.mov, five seconds a slide
  kn movie --seconds 8 --width 1280 -o talk.mp4 talk.key  Eight seconds a slide, 1280 pixels wide, as MP4
```

## `kn serve`

```text
kn serve - A read-only web viewer for the decks in a folder

Usage: kn serve [--addr HOST:PORT] DIR

Shows the .key files and bundles below DIR as a folder tree and renders a deck as
one page like `kn html`, loading its pictures and movies from the deck on demand. A
deck's URL is /deck/PATH#SLIDE, so a reload stays on the slide. Serves only entries
the rendered slides use, and only its own script. Bind it to a private address.

Keys: arrows, Page Up/Down, Space, Home, End move between slides; P presents (Esc
leaves); B, I, N toggle the file browser, info and notes panes; H shows or hides
skipped slides; G switches to a grid; T shows Keynote's thumbnail on each slide; D
lays Keynote's thumbnail over the whole slide as a difference (same areas go black),
pressed again as a 50% onion skin, then off. The Media view lists every picture and
movie; the Markdown view shows the deck as Markdown, previewed or as source, with a
download link. X exports chosen slides as a PDF (through the browser's print dialog)
or an HTML zip. Click a picture to zoom.

Arguments:
  DIR  The folder to browse

Options:
      --addr HOST:PORT  Where to listen (default: 127.0.0.1:8650; port 0 picks a free one)
  -h, --help            Print this help

Output:
  Serves until interrupted; logs the bound address on standard output.

Examples:
  kn serve ~/decks                  Browse at http://127.0.0.1:8650/
  kn serve --addr 127.0.0.1:9000 .  Another port
```

## `kn info`

```text
kn info - Generation, container and contents of a presentation

Usage: kn info FILE

Prints the generation (apxl1 = Keynote 1, apxl2 = Keynote 2-5, iwa = Keynote 6+),
how it is stored, the number of package entries, slides (hidden ones included) and
masters, the document's title, authors, keywords and comment when it stores them
(Keynote 2-5), the slide size, format version, the builds that saved it, language,
the show settings (type, loop, self-playing delays, restart when idle) and how many
slides are indented in slide groups, whether it is password protected, and for
Keynote 6+ the number of objects and any component that could not be decoded.
A password-protected file needs --password PASSWORD (or KN_PASSWORD).

Arguments:
  FILE  A .key file or .key bundle folder (Keynote 1 to today)

Options:
  -h, --help  Print this help

Output:
  One `name: value` line per fact on standard output.

Examples:
  kn info talk.key                    What the presentation holds
  kn info talk.key | grep generation  Just the generation
```

## `kn dump`

```text
kn dump - List the stored objects (Keynote 6+) for format research

Usage: kn dump [--fields] [--type N] [--component NAME] FILE

Lists the protobuf objects of a Keynote 6+ presentation, for working out the
format (see docs/format/). Older generations have no objects.

Arguments:
  FILE  A .key file or .key bundle folder (Keynote 1 to today)

Options:
      --fields          Also print every protobuf field: printable UTF-8 as a string, else a
                        value that parses as a message as an indented block, else the first
                        32 bytes in hex (default: off)
      --type N          Only objects whose first message has registry type N (default: all)
      --component NAME  Only objects of this component, e.g. Index/Slide-1.iwa (default: all)
  -h, --help            Print this help

Output:
  One line per object on standard output: identifier, type, component, payload
  size, references.

Examples:
  kn dump --type 2001 --fields talk.key  Every text storage, field by field
```

## `kn version`

```text
kn version - Version and build; --check looks for a newer release

Usage: kn version [--check]

Prints the version and the release build it came from. With --check it also asks
GitHub for the latest release (needs curl, or the GitHub CLI `gh` logged in for a
private repository).

Options:
      --check  Also report whether a newer release exists (default: off)
  -h, --help   Print this help

Output:
  `kn VERSION (TARGET)`, and with --check one more line, on standard output.

Examples:
  kn version --check  Installed and latest version
```

## `kn update`

```text
kn update - Replace this kn with the latest release

Usage: kn update [--check] [--force] [--version TAG]

Finds the latest release on GitHub and, when it is newer, runs the same install.sh
as a first install with the folder of this kn as target: the download is checked
against the release's SHA256SUMS before it replaces the binary. Needs curl (or wget);
for a private repository the GitHub CLI `gh`, logged in.

Options:
      --check        Only report the installed and the latest version (default: off)
      --force        Reinstall even when already up to date (default: off)
      --version TAG  Install this release, e.g. v1.1.0, also an older one (default: latest)
  -h, --help         Print this help

Output:
  Progress on standard output; the binary next to this kn is replaced.

Examples:
  kn update                   Update when a newer release exists
  kn update --version v1.1.0  Install a given release
```

## `kn help`

```text
kn help - Help for one command

Usage: kn help [COMMAND]

Prints the help of COMMAND (the same as `kn COMMAND --help`), or without one the
list of commands (`kn --help`).

Arguments:
  COMMAND  One of the commands above

Options:
  -h, --help  Print this help

Output:
  The help on standard output.

Examples:
  kn help html  Options of `kn html`
```

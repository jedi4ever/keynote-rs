//! Help for the export commands: `pdf` and `movie` (with a browser the user has), `pptx`.

use super::{convert, CommandHelp, FILE};

/// The overview's Convert group, in order.
pub(crate) const CONVERT: &[&CommandHelp] = &[&convert::HTML, &PDF, &PPTX, &MOVIE, &convert::SERVE];

pub(crate) const PDF: CommandHelp = CommandHelp {
    name: "pdf",
    summary: "The deck as a PDF, one slide per page",
    usage: &["pdf [-o FILE.pdf] [--slides LIST] FILE"],
    about: "Writes a PDF with one slide per page at the slide's own size: what the page of\n\
`kn html --print` shows, printed for you. Text stays text (it can be searched and\n\
copied). Slides skipped in the show are left out.\n\n\
It needs a Chrome or Chromium you have installed; it is not part of kn. Set KN_CHROME\n\
to name the program, KN_CHROME_ARGS for extra browser options. Fonts come from this\n\
computer, so text can wrap differently from Keynote.",
    arguments: &[FILE],
    options: &[
        (
            "-o, --output FILE",
            "The PDF to write (default: FILE with the extension .pdf)",
        ),
        (
            "--slides LIST",
            "Only these slides, e.g. 1-3,7 or 10- (default: all)",
        ),
    ],
    output: "The PDF file; a summary line on standard output.",
    examples: &[
        ("kn pdf talk.key", "Write talk.pdf"),
        (
            "kn pdf --slides 1-10 -o start.pdf talk.key",
            "The first ten slides",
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

pub(crate) const PPTX: CommandHelp = CommandHelp {
    name: "pptx",
    summary: "The deck as a PowerPoint file",
    usage: &["pptx [-o FILE.pptx] [--slides LIST] FILE"],
    about: "Writes a PowerPoint (.pptx) file with one slide per slide: text boxes (fonts, sizes,\n\
colours, bold, italic, underline, strike-through, alignment, line spacing, indents,\n\
bullets and numbers), shapes from their outlines (fills, lines, shadows, opacity),\n\
pictures (cropped, faded, Instant Alpha outlines; TIFF and PDF pictures as PNG), movies\n\
and sounds, tables, backgrounds, speaker notes and links. Every object is placed on its\n\
slide as it is drawn, the master's objects under the slide's own; slides skipped in the\n\
show stay in the file, hidden. Text is laid out by PowerPoint with the deck's font names,\n\
so it can wrap differently; boxes Keynote grows with their text get an estimated height.\n\n\
Not carried over, and counted on one line on standard error: builds, transitions,\n\
charts, comments, pictures and movies not in the file, Keynote's theme pictures (grey),\n\
text shadows, outlined text (written filled), right indents, picture bullets (written as\n\
dots). Contact and curved shadows become drop shadows; title case is written as\n\
capitalised text; line-end marks are shapes of their own. No masters, layouts or\n\
placeholders are written.",
    arguments: &[FILE],
    options: &[
        (
            "-o, --output FILE",
            "The file to write (default: FILE with the extension .pptx)",
        ),
        (
            "--slides LIST",
            "Only these slides, e.g. 1-3,7 or 10- (default: all)",
        ),
    ],
    output: "The .pptx file; a summary line on standard output, and what was not carried over\n\
on standard error.",
    examples: &[
        ("kn pptx talk.key", "Write talk.pptx"),
        (
            "kn pptx --slides 1-10 -o start.pptx talk.key",
            "The first ten slides",
        ),
    ],
};

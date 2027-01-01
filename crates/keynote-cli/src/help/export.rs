//! Help for the commands that export with a browser the user has: `pdf`, `movie`.

use super::{convert, CommandHelp, FILE};

/// The overview's Convert group, in order.
pub(crate) const CONVERT: &[&CommandHelp] = &[&convert::HTML, &PDF, &MOVIE, &convert::SERVE];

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

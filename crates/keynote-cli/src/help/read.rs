//! Help for the commands that read the content: `text`, `table`, `media`.

use super::{CommandHelp, FILE};

pub(crate) const TEXT: CommandHelp = CommandHelp {
    name: "text",
    summary: "The text of every slide, optionally with speaker notes",
    usage: &["text [--notes] [--comments] [--frames] [--styles] FILE"],
    about: "Prints `--- slide N (MASTER) ---` before each slide (hidden slides included), then\n\
the text of its visible placeholders, text boxes and shapes in stored order: one\n\
paragraph per line, a blank line between objects. Tables are printed by `kn table`.",
    arguments: &[FILE],
    options: &[
        (
            "--notes",
            "Also print the speaker notes, after a `notes:` line (default: off)",
        ),
        (
            "--comments",
            "Also print comments, each after `comment:` or `comment (AUTHOR, TIME,\non WHAT):` with what is stored (default: off)",
        ),
        (
            "--frames",
            "Print `[frame X Y WIDTH HEIGHT]` (points) before each object's and\ncomment's text (default: off)",
        ),
        (
            "--styles",
            "Print runs as `{FONT SIZEpt bold italic #rrggbb link URL}text`, after\n\
`[align A]` when the paragraph has an alignment (default: off)",
        ),
    ],
    output: "UTF-8 text on standard output; nothing is written to disk.",
    examples: &[
        ("kn text talk.key", "The text of every slide"),
        (
            "kn text --notes talk.key > talk.txt",
            "With speaker notes, into a file",
        ),
        (
            "kn text --styles talk.key",
            "Fonts, sizes and colours of every run",
        ),
    ],
};

pub(crate) const TABLE: CommandHelp = CommandHelp {
    name: "table",
    summary: "Every table as tab-separated rows",
    usage: &["table FILE"],
    about: "Prints `--- slide N table M (R x C) ---` before each table, then one line per row with\n\
cells separated by tabs. Covered (merged) cells are empty; dates are UTC ISO 8601,\n\
durations in seconds, booleans TRUE/FALSE, formulas their stored result; `?` marks a\n\
cell this reader cannot decode yet.",
    arguments: &[FILE],
    options: &[],
    output: "Tab-separated text on standard output.",
    examples: &[("kn table talk.key > tables.tsv", "Every table into one file")],
};

pub(crate) const MEDIA: CommandHelp = CommandHelp {
    name: "media",
    summary: "List or extract the pictures, movies and sounds on the slides",
    usage: &["media [--slides LIST] FILE", "media -o DIR [--slides LIST] [--png] FILE"],
    about: "Without `-o`, prints one line per picture, movie or sound on each slide: slide number,\n\
kind (picture, movie or sound), MIME type, size in bytes and the entry inside the\n\
file, separated by tabs. With `-o DIR`, writes each stored file once into DIR under its own name, exactly\n\
as stored. Pictures of masters, fills and movie posters are not included.",
    arguments: &[FILE],
    options: &[
        ("-o, --output DIR", "Write the files into DIR, created if missing (default: list only)"),
        ("--slides LIST", "Only these slides, e.g. `1-3,7` (default: all)"),
        (
            "--png",
            "With `-o`: write TIFF pictures (pasted screenshots) and PDF pictures\n(vector art, first page) as PNG, which browsers can show (default:\noff, files as stored)",
        ),
    ],
    output: "A tab-separated list on standard output, or files in DIR and a one-line summary.",
    examples: &[
        ("kn media talk.key", "What pictures and movies the slides hold"),
        ("kn media -o talk-media talk.key", "Extract them all"),
        ("kn media -o shots --slides 3-5 --png talk.key", "Pictures of slides 3 to 5, TIFFs and PDFs as PNG"),
    ],
};

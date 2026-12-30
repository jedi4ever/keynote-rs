//! Help for the commands that read the content: `text`, `table`.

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
            "Also print comments, each after `comment:` or `comment (AUTHOR):`\n(default: off)",
        ),
        (
            "--frames",
            "Print `[frame X Y WIDTH HEIGHT]` (points) before each object's text\n(default: off)",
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

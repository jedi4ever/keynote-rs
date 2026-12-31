//! Help for the commands that look at the file itself: `info`, `dump`.

use super::{CommandHelp, FILE};

pub(crate) const INFO: CommandHelp = CommandHelp {
    name: "info",
    summary: "Generation, container and contents of a presentation",
    usage: &["info FILE"],
    about: "Prints the generation (apxl1 = Keynote 1, apxl2 = Keynote 2-5, iwa = Keynote 6+),\n\
how it is stored, the number of package entries, slides (hidden ones included) and\n\
masters, the document's title, authors, keywords and comment when it stores them\n\
(Keynote 2-5), and for Keynote 6+ the number of objects and any component that could\n\
not be decoded.",
    arguments: &[FILE],
    options: &[],
    output: "One `name: value` line per fact on standard output.",
    examples: &[
        ("kn info talk.key", "What the presentation holds"),
        ("kn info talk.key | grep generation", "Just the generation"),
    ],
};

pub(crate) const DUMP: CommandHelp = CommandHelp {
    name: "dump",
    summary: "List the stored objects (Keynote 6+) for format research",
    usage: &["dump [--fields] [--type N] [--component NAME] FILE"],
    about: "Lists the protobuf objects of a Keynote 6+ presentation, for working out the\n\
format (see docs/format/). Older generations have no objects.",
    arguments: &[FILE],
    options: &[
        (
            "--fields",
            "Also print every protobuf field: printable UTF-8 as a string, else a\n\
value that parses as a message as an indented block, else the first\n\
32 bytes in hex (default: off)",
        ),
        (
            "--type N",
            "Only objects whose first message has registry type N (default: all)",
        ),
        (
            "--component NAME",
            "Only objects of this component, e.g. Index/Slide-1.iwa (default: all)",
        ),
    ],
    output: "One line per object on standard output: identifier, type, component, payload\n\
size, references.",
    examples: &[(
        "kn dump --type 2001 --fields talk.key",
        "Every text storage, field by field",
    )],
};

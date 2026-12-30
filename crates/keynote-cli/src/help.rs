use std::io::Write;

use crate::Failure;

const OVERVIEW: &str = "\
kn - read Apple Keynote presentations (Keynote 1 to today) without Keynote

Usage: kn <command> [options] FILE

Inspect:
  info     Generation, container and contents of a presentation
  dump     List the stored objects (Keynote 6+) for format research

Other:
  help <command>   Help for one command
  --version        Print the version

Examples:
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

pub(crate) fn overview(out: &mut dyn Write) -> Result<(), Failure> {
    Ok(out.write_all(OVERVIEW.as_bytes())?)
}

pub(crate) fn command(name: &str, out: &mut dyn Write) -> Result<(), Failure> {
    let text = match name {
        "info" => INFO,
        "dump" => DUMP,
        _ => return Err(Failure::Usage(format!("no help for `{name}`"))),
    };
    Ok(out.write_all(text.as_bytes())?)
}

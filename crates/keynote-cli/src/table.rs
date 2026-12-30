use std::io::Write;
use std::path::Path;

use crate::Failure;

/// Prints every table as tab-separated rows under `--- slide N table M (R x C) ---`.
pub(crate) fn run(args: &[String], out: &mut dyn Write) -> Result<(), Failure> {
    let [file] = args else {
        return Err(Failure::Usage("`kn table` takes one FILE".into()));
    };
    if file.starts_with('-') {
        return Err(Failure::Usage(format!("unknown option `{file}`")));
    }
    let deck = crate::open(Path::new(file))?;
    let mut previous = None;
    let mut number = 0;
    for (slide, table) in deck.tables() {
        number = if previous == Some(slide) { number + 1 } else { 1 };
        previous = Some(slide);
        writeln!(
            out,
            "--- slide {} table {number} ({} x {}) ---",
            slide + 1,
            table.rows,
            table.columns
        )?;
        out.write_all(table.to_tsv().as_bytes())?;
    }
    Ok(())
}

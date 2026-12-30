use std::io::Write;
use std::path::Path;

use keynote::{CellValue, Table};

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
    for (index, slide) in deck.slides().iter().enumerate() {
        for (number, table) in slide.tables.iter().enumerate() {
            writeln!(
                out,
                "--- slide {} table {} ({} x {}) ---",
                index + 1,
                number + 1,
                table.rows,
                table.columns
            )?;
            write_table(table, out)?;
        }
    }
    Ok(())
}

fn write_table(table: &Table, out: &mut dyn Write) -> std::io::Result<()> {
    for row in 0..table.rows {
        let cells: Vec<String> = (0..table.columns)
            .map(|c| table.cell(row, c).map_or(String::new(), |cell| show(&cell.value)))
            .collect();
        writeln!(out, "{}", cells.join("\t"))?;
    }
    Ok(())
}

/// Tabs and newlines in text become spaces so a row stays one line.
fn show(value: &CellValue) -> String {
    match value {
        CellValue::Empty | CellValue::Covered => String::new(),
        CellValue::Unread => "?".into(),
        CellValue::Text(text) => text.replace(['\t', '\n', '\u{2028}'], " "),
        CellValue::Number(n) => n.to_string(),
        CellValue::Bool(b) => if *b { "TRUE" } else { "FALSE" }.into(),
        CellValue::Date(seconds) => {
            let (y, mo, d, h, mi, s) = keynote::calendar(*seconds);
            format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z")
        }
        CellValue::Duration(seconds) => format!("{seconds}s"),
    }
}

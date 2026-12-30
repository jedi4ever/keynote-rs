use std::fmt::Write;

use keynote::{CellValue, Table};

use crate::escape::escape;

/// A table as an absolutely positioned `<table>`; covered cells are left out and spanning
/// cells carry `rowspan` / `colspan`.
pub(crate) fn table_html(table: &Table) -> String {
    let mut out = String::from("<table class=\"kn\"");
    if let Some(f) = &table.frame {
        let _ = write!(
            out,
            " style=\"left:{}px;top:{}px;width:{}px;height:{}px\"",
            f.x, f.y, f.width, f.height
        );
    }
    out.push('>');
    for row in table.cells.chunks(table.columns.max(1)) {
        out.push_str("<tr>");
        for cell in row.iter().filter(|c| c.value != CellValue::Covered) {
            out.push_str("<td");
            if cell.row_span > 1 {
                let _ = write!(out, " rowspan=\"{}\"", cell.row_span);
            }
            if cell.column_span > 1 {
                let _ = write!(out, " colspan=\"{}\"", cell.column_span);
            }
            let _ = write!(out, ">{}</td>", escape(&value_text(&cell.value)));
        }
        out.push_str("</tr>");
    }
    out.push_str("</table>");
    out
}

pub(crate) fn value_text(value: &CellValue) -> String {
    match value {
        CellValue::Text(text) => text.clone(),
        CellValue::Number(n) | CellValue::Duration(n) => format!("{n}"),
        CellValue::Bool(b) => if *b { "TRUE" } else { "FALSE" }.to_owned(),
        CellValue::Date(seconds) => {
            let (y, mo, d, h, mi, s) = keynote::calendar(*seconds);
            format!("{y:04}-{mo:02}-{d:02} {h:02}:{mi:02}:{s:02}")
        }
        CellValue::Empty | CellValue::Covered | CellValue::Unread => String::new(),
    }
}

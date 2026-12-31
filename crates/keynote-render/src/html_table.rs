use std::fmt::Write;

use keynote::{CellValue, Table};

use crate::escape::escape;
use crate::html_fill::fill_css;

/// A table as an absolutely positioned `<table>` (covered cells left out, spanning cells
/// with `rowspan` / `colspan`), sized by its stored column widths and row heights, cells
/// painted with their fills; read grid lines are drawn over it as SVG.
pub(crate) fn table_html(table: &Table, url: &dyn Fn(&str) -> String) -> String {
    let edges = Edges::of(table);
    let mut out = String::from("<table class=\"kn\"");
    if let Some(f) = &table.frame {
        let _ = write!(
            out,
            " style=\"left:{}px;top:{}px;width:{}px;height:{}px\"",
            f.x, f.y, f.width, f.height
        );
    }
    out.push('>');
    if let Some(edges) = &edges {
        out.push_str("<colgroup>");
        for w in edges.columns.windows(2) {
            let _ = write!(out, "<col style=\"width:{:.2}px\">", w[1] - w[0]);
        }
        out.push_str("</colgroup>");
    }
    let border = if table.style.lines.is_some() {
        "border:none;"
    } else {
        ""
    };
    for (r, row) in table.cells.chunks(table.columns.max(1)).enumerate() {
        match edges.as_ref().and_then(|e| e.rows.get(r..r + 2)) {
            Some(y) => {
                let _ = write!(out, "<tr style=\"height:{:.2}px\">", y[1] - y[0]);
            }
            None => out.push_str("<tr>"),
        }
        for cell in row.iter().filter(|c| c.value != CellValue::Covered) {
            out.push_str("<td");
            if cell.row_span > 1 {
                let _ = write!(out, " rowspan=\"{}\"", cell.row_span);
            }
            if cell.column_span > 1 {
                let _ = write!(out, " colspan=\"{}\"", cell.column_span);
            }
            let fill = cell.fill.as_ref().map(|f| fill_css(f, url)).unwrap_or_default();
            let mut text = crate::html_table_text::text_css(cell);
            // Numbers, dates and the like stay on one line (clipped), text wraps.
            if !matches!(cell.value, CellValue::Text(_) | CellValue::Empty) {
                text.push_str("white-space:nowrap;");
            }
            if !fill.is_empty() || !border.is_empty() || !text.is_empty() {
                let _ = write!(out, " style=\"{fill}{border}{text}\"");
            }
            // Text never grows a row past its stored height (td padding is 2px each side).
            let span = edges
                .as_ref()
                .and_then(|e| e.rows.get(r + cell.row_span as usize).zip(e.rows.get(r)));
            match span {
                Some((bottom, top)) => {
                    let _ = write!(
                        out,
                        "><div style=\"max-height:{:.2}px;overflow:hidden\">{}</div></td>",
                        (bottom - top - 4.0).max(0.0),
                        escape(&value_text(&cell.value))
                    );
                }
                None => {
                    let _ = write!(out, ">{}</td>", escape(&value_text(&cell.value)));
                }
            }
        }
        out.push_str("</tr>");
    }
    out.push_str("</table>");
    if let (Some(edges), Some(frame)) = (&edges, &table.frame) {
        crate::html_table_lines::lines_svg(table, &edges.columns, &edges.rows, frame, &mut out);
    }
    out
}

/// Column and row edges in points from the table's top left, scaled to its frame.
struct Edges {
    columns: Vec<f64>,
    rows: Vec<f64>,
}

impl Edges {
    /// Stored sizes, else equal shares of the frame; `None` without either.
    fn of(table: &Table) -> Option<Self> {
        let frame = table.frame.as_ref();
        let edges = |sizes: &[f64], count: usize, total: Option<f64>| -> Option<Vec<f64>> {
            let sizes = if sizes.len() == count && count > 0 {
                sizes.to_vec()
            } else {
                #[allow(clippy::cast_precision_loss)] // a cell count
                let share = total? / count.max(1) as f64;
                vec![share; count]
            };
            let sum: f64 = sizes.iter().sum();
            let scale = total.filter(|_| sum > 0.0).map_or(1.0, |t| t / sum);
            let mut at = 0.0;
            let mut out = vec![0.0];
            for size in sizes {
                at += size * scale;
                out.push(at);
            }
            Some(out)
        };
        Some(Self {
            columns: edges(&table.style.column_widths, table.columns, frame.map(|f| f.width))?,
            rows: edges(&table.style.row_heights, table.rows, frame.map(|f| f.height))?,
        })
    }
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

#[cfg(test)]
mod tests {
    use keynote::{Cell, CellValue, Color, Fill, Frame, Table, TableStyle};

    use super::table_html;

    #[test]
    fn stored_sizes_scale_to_the_frame_and_fills_paint_cells() {
        let mut cells = vec![Cell::new(CellValue::Empty); 2];
        cells[1].fill = Some(Fill::Color(Color {
            red: 1.0,
            green: 0.0,
            blue: 0.0,
            alpha: 1.0,
            ..Color::default()
        }));
        cells[1].text_style.size = Some(30.0);
        cells[1].alignment = Some(keynote::Alignment::Center);
        let table = Table {
            rows: 1,
            columns: 2,
            cells,
            frame: Some(Frame {
                x: 0.0,
                y: 0.0,
                width: 200.0,
                height: 50.0,
            }),
            style: TableStyle {
                column_widths: vec![30.0, 70.0],
                row_heights: vec![25.0],
                ..TableStyle::default()
            },
        };
        let html = table_html(&table, &|s| s.to_owned());
        assert!(
            html.contains("<col style=\"width:60.00px\"><col style=\"width:140.00px\">"),
            "{html}"
        );
        assert!(html.contains("<tr style=\"height:50.00px\">"), "{html}");
        assert!(
            html.contains("<div style=\"max-height:46.00px;overflow:hidden\"></div>"),
            "{html}"
        );
        assert!(
            html.contains("background:rgba(255,0,0,1);font-size:30px;text-align:center;"),
            "{html}"
        );
        assert!(!html.contains("<svg"), "no lines read: the default grid");
    }
}

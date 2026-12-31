use std::fmt::Write;

use keynote::{CellValue, Table};

use crate::html_fill::fill_css;

/// A table as an absolutely positioned `<table>` (covered cells left out, spanning cells
/// with `rowspan` / `colspan`), sized by its stored column widths and row heights, cells
/// painted with their fills; read grid lines are drawn over it as SVG.
pub(crate) fn table_html(table: &Table, url: &dyn Fn(&str) -> String) -> String {
    let frame = crate::html_table_edges::drawn_frame(table);
    let edges = crate::html_table_edges::Edges::of(table, frame.as_ref());
    let grows = table
        .frame
        .zip(frame)
        .is_some_and(|(stored, drawn)| stored.height > drawn.height + 2.0);
    let mut out = String::from("<table class=\"kn\"");
    if let Some(f) = &frame {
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
            if crate::html_table_text::one_line(cell) {
                text.push_str("white-space:nowrap;");
            }
            if !fill.is_empty() || !border.is_empty() || !text.is_empty() {
                let _ = write!(out, " style=\"{fill}{border}{text}\"");
            }
            let content = crate::html_table_controls::content(cell);
            // Text never grows a row past its stored height (inside the cell's padding),
            // unless the drawable is taller than the stored rows: Keynote grew them.
            let span = edges
                .as_ref()
                .filter(|_| !grows)
                .and_then(|e| e.rows.get(r + cell.row_span as usize).zip(e.rows.get(r)));
            match span {
                Some((bottom, top)) => {
                    let _ = write!(
                        out,
                        "><div style=\"max-height:{:.2}px;overflow:hidden\">{content}</div></td>",
                        crate::html_table_text::inner_height(cell, bottom - top),
                    );
                }
                None => {
                    let _ = write!(out, ">{content}</td>");
                }
            }
        }
        out.push_str("</tr>");
    }
    out.push_str("</table>");
    if let (Some(edges), Some(frame)) = (&edges, &frame) {
        crate::html_table_lines::lines_svg(table, &edges.columns, &edges.rows, frame, &mut out);
    }
    out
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
            name: None,
            name_shown: None,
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

    #[test]
    fn natural_size_tables_keep_their_stored_sizes() {
        let table = Table {
            rows: 1,
            columns: 2,
            cells: vec![Cell::new(CellValue::Empty); 2],
            frame: Some(Frame {
                x: 5.0,
                y: 6.0,
                width: 200.0,
                height: 50.0,
            }),
            style: TableStyle {
                column_widths: vec![30.0, 70.0],
                row_heights: vec![25.0],
                natural_size: true,
                ..TableStyle::default()
            },
            name: None,
            name_shown: None,
        };
        let html = table_html(&table, &|s| s.to_owned());
        assert!(
            html.contains("left:5px;top:6px;width:100px;height:25px"),
            "{html}"
        );
        assert!(html.contains("<col style=\"width:30.00px\">"), "{html}");
        assert!(html.contains("<tr style=\"height:25.00px\">"), "{html}");
        assert!(
            !html.contains("max-height"),
            "taller drawable: rows grow with text"
        );
        let mut fits = table.clone();
        fits.frame = fits.frame.map(|f| Frame { height: 25.0, ..f });
        let html = table_html(&fits, &|s| s.to_owned());
        assert!(html.contains("max-height:21.00px"), "{html}");
    }
}

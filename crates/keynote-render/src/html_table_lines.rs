//! A table's grid lines as one SVG over the table: runs of equal segments become one path,
//! so dash patterns continue across cells as Keynote draws them.

use std::fmt::Write;

use keynote::{Frame, Stroke, Table};

/// SVG stroke attributes: colour, width, dashes (a dash of almost no length is a dot,
/// drawn round as Keynote does).
fn stroke_attributes(stroke: &Stroke) -> String {
    let mut out = format!(
        " stroke=\"{}\" stroke-width=\"{:.2}\"",
        crate::css_color::svg(&stroke.color),
        stroke.width
    );
    if !stroke.dashes.is_empty() {
        let list: Vec<String> = stroke.dashes.iter().map(|v| format!("{v:.2}")).collect();
        let _ = write!(out, " stroke-dasharray=\"{}\"", list.join(" "));
    }
    if stroke.round || stroke.dashes.iter().step_by(2).any(|d| *d < 0.5) {
        out.push_str(" stroke-linecap=\"round\"");
    }
    out
}

/// Appends one path per run of equal segments; `columns` and `rows` are the cell edges.
pub(crate) fn lines_svg(table: &Table, columns: &[f64], rows: &[f64], frame: &Frame, out: &mut String) {
    let Some(lines) = &table.style.lines else {
        return;
    };
    let mut paths = String::new();
    let mut run = |stroke: Option<&Stroke>, from: (f64, f64), to: (f64, f64)| {
        if let Some(s) = stroke {
            let _ = write!(
                paths,
                "<path d=\"M{:.2} {:.2}L{:.2} {:.2}\"{}/>",
                from.0,
                from.1,
                to.0,
                to.1,
                stroke_attributes(s)
            );
        }
    };
    for (line, y) in rows.iter().enumerate() {
        let mut start = 0;
        for column in 1..=table.columns {
            let current = lines.horizontal(line, start);
            if column == table.columns || lines.horizontal(line, column) != current {
                run(current, (columns[start], *y), (columns[column], *y));
                start = column;
            }
        }
    }
    for (line, x) in columns.iter().enumerate() {
        let mut start = 0;
        for row in 1..=table.rows {
            let current = lines.vertical(line, start);
            if row == table.rows || lines.vertical(line, row) != current {
                run(current, (*x, rows[start]), (*x, rows[row]));
                start = row;
            }
        }
    }
    if paths.is_empty() {
        return;
    }
    let _ = write!(
        out,
        "<svg class=\"kn-grid\" style=\"position:absolute;left:{}px;top:{}px;overflow:visible;pointer-events:none\" width=\"{}\" height=\"{}\" fill=\"none\">{paths}</svg>",
        frame.x, frame.y, frame.width, frame.height
    );
}

#[cfg(test)]
mod tests {
    use keynote::{Cell, CellValue, Color, Frame, GridLines, Stroke, Table, TableStyle};

    use crate::html_table::table_html;

    fn table(lines: Option<GridLines>) -> Table {
        Table {
            rows: 1,
            columns: 2,
            cells: vec![Cell::new(CellValue::Empty); 2],
            frame: Some(Frame {
                x: 0.0,
                y: 0.0,
                width: 20.0,
                height: 10.0,
            }),
            style: TableStyle {
                lines,
                ..TableStyle::default()
            },
            name: None,
            name_shown: None,
        }
    }

    #[test]
    fn read_lines_replace_the_default_grid() {
        let plain = table_html(&table(None), &|s| s.to_owned());
        assert!(!plain.contains("border:none") && !plain.contains("<svg"));
        let html = table_html(&table(Some(GridLines::new(1, 2))), &|s| s.to_owned());
        assert!(html.contains("border:none;") && !html.contains("<svg"), "{html}");
    }

    #[test]
    fn equal_segments_join_and_dots_are_round() {
        let color = Color {
            red: 0.0,
            green: 0.0,
            blue: 1.0,
            alpha: 1.0,
            ..Color::default()
        };
        let dotted = Stroke {
            color,
            width: 2.0,
            dashes: vec![0.002, 4.0],
            round: false,
            start: None,
            end: None,
        };
        let mut lines = GridLines::new(1, 2);
        lines.set_horizontal(0, 0, Some(dotted.clone()));
        lines.set_horizontal(0, 1, Some(dotted));
        let html = table_html(&table(Some(lines)), &|s| s.to_owned());
        assert!(html.contains("<path d=\"M0.00 0.00L20.00 0.00\" stroke=\"rgba(0,0,255,1)\" stroke-width=\"2.00\" stroke-dasharray=\"0.00 4.00\" stroke-linecap=\"round\"/>"), "{html}");
        assert_eq!(html.matches("<path").count(), 1);
    }
}

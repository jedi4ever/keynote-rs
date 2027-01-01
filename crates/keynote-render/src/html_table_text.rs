//! The text of a table cell: its properties as CSS, its padding and vertical alignment, and
//! its content (plain text, or rich text drawn like a text box's paragraphs).

use std::fmt::Write;

use keynote::{Alignment, Cell, CellValue, VerticalAlign};

use crate::escape::escape;
use crate::fonts::font_css;

/// Padding the stylesheet gives cells without a stored padding: top and bottom.
const DEFAULT_PADDING: f64 = 2.0;

/// Font, size, weight, slant, colour, alignment, padding and vertical alignment.
pub(crate) fn text_css(cell: &Cell) -> String {
    let style = &cell.text_style;
    let mut css = style.font.as_deref().map(font_css).unwrap_or_default();
    if let Some(size) = style.size {
        let _ = write!(css, "font-size:{size}px;");
    }
    match style.bold {
        Some(true) => css.push_str("font-weight:700;"),
        Some(false) => css.push_str("font-weight:400;"),
        None => {}
    }
    if style.italic == Some(true) {
        css.push_str("font-style:italic;");
    }
    if let Some(c) = style.color {
        css.push_str(&crate::css_color::declarations("color", &[&c], &|paint| {
            paint(&c)
        }));
    }
    let align = match cell.alignment {
        Some(Alignment::Left) => "left",
        Some(Alignment::Right) => "right",
        Some(Alignment::Center) => "center",
        Some(Alignment::Justified) => "justify",
        Some(Alignment::Natural) | None => "",
    };
    if !align.is_empty() {
        let _ = write!(css, "text-align:{align};");
    }
    if let Some([left, top, right, bottom]) = cell.padding {
        let _ = write!(css, "padding:{top}px {right}px {bottom}px {left}px;");
    }
    match cell.vertical {
        Some(VerticalAlign::Top) => css.push_str("vertical-align:top;"),
        Some(VerticalAlign::Middle) => css.push_str("vertical-align:middle;"),
        Some(VerticalAlign::Bottom) => css.push_str("vertical-align:bottom;"),
        None => {}
    }
    css
}

/// The height left for text in a cell `height` points high, inside its padding.
pub(crate) fn inner_height(cell: &Cell, height: f64) -> f64 {
    let (top, bottom) = cell
        .padding
        .map_or((DEFAULT_PADDING, DEFAULT_PADDING), |p| (p[1], p[3]));
    (height - top - bottom).max(0.0)
}

/// The cell's content: its paragraphs (runs keep their own font, size, weight and colour;
/// what they leave unset comes from the cell), else its value as escaped plain text.
pub(crate) fn content_html(cell: &Cell, value: &str) -> String {
    if cell.paragraphs.is_empty() {
        return escape(value);
    }
    let mut out = String::new();
    for paragraph in &cell.paragraphs {
        crate::html_paragraph::paragraph_html(paragraph, &mut out);
    }
    out
}

/// Whether the cell keeps to one line: numbers, dates and the like (text wraps).
pub(crate) fn one_line(cell: &Cell) -> bool {
    !matches!(cell.value, CellValue::Text(_) | CellValue::Empty)
}

#[cfg(test)]
mod tests {
    use keynote::{Cell, CellValue, CharStyle, Frame, Paragraph, Run, Table, TableStyle, VerticalAlign};

    fn run(text: &str, bold: bool) -> Run {
        Run {
            text: text.to_owned(),
            style: CharStyle {
                bold: Some(bold),
                size: Some(20.0),
                ..CharStyle::default()
            },
            link: None,
            picture: None,
        }
    }

    #[test]
    fn rich_cells_draw_their_runs_inside_their_padding() {
        let mut cell = Cell::new(CellValue::Text("Big small\nNext".to_owned()));
        cell.paragraphs = vec![
            Paragraph {
                runs: vec![run("Big ", true), run("small", false)],
                ..Paragraph::default()
            },
            Paragraph {
                runs: vec![run("Next", false)],
                ..Paragraph::default()
            },
        ];
        cell.padding = Some([1.0, 4.0, 2.0, 6.0]);
        cell.vertical = Some(VerticalAlign::Bottom);
        let table = Table {
            rows: 1,
            columns: 1,
            cells: vec![cell],
            frame: Some(Frame {
                x: 0.0,
                y: 0.0,
                width: 100.0,
                height: 50.0,
            }),
            style: TableStyle::default(),
            name: None,
            name_shown: None,
        };
        let html = crate::html_table::table_html(&table, &|s| s.to_owned());
        assert!(
            html.contains("padding:4px 2px 6px 1px;vertical-align:bottom;"),
            "{html}"
        );
        assert!(
            html.contains("max-height:40.00px"),
            "50 minus 4 and 6 padding: {html}"
        );
        assert_eq!(html.matches("<p ").count(), 2, "{html}");
        assert!(html.contains("font-weight:700;\">Big </span>"), "{html}");
        assert!(!html.contains("white-space:nowrap"), "text wraps: {html}");
    }

    #[test]
    fn cells_keep_line_breaks_and_break_long_words() {
        let cell = Cell::new(CellValue::Text("one\ntwo".to_owned()));
        assert_eq!(super::content_html(&cell, "one\ntwo"), "one\ntwo");
        let rule = crate::STYLE.split("table.kn td{").nth(1).unwrap();
        let rule = &rule[..rule.find('}').unwrap()];
        assert!(rule.contains("white-space:pre-wrap"), "{rule}");
        assert!(rule.contains("overflow-wrap:break-word"), "{rule}");
        assert!(
            crate::STYLE.contains("table.kn .label{display:inline-block"),
            "list labels hang in cells as in text boxes"
        );
    }
}

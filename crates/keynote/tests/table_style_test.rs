#[allow(dead_code)] // shared builders; this test uses some of them
mod table_parts;

use keynote::{Color, Fill, Stroke, Table};
use table_parts::styled::styled_table_with;
use table_parts::table_style;

/// A 3 x 3 Keynote 6 table: one header row and column, a styled cell at (1, 1), banded
/// rows, table-style strokes and one custom stroke on top of cell (2, 2).
fn styled_table() -> Table {
    styled_table_with(&table_style())
}

fn rgb(fill: Option<&Fill>) -> Option<(f64, f64, f64)> {
    match fill? {
        Fill::Color(Color { red, green, blue, .. }) => Some((
            (red * 10.0).round() / 10.0,
            (green * 10.0).round() / 10.0,
            (blue * 10.0).round() / 10.0,
        )),
        _ => None,
    }
}

#[test]
fn iwa_cells_take_area_banded_and_own_fills() {
    let table = styled_table();
    assert_eq!((table.style.header_rows, table.style.header_columns), (1, 1));
    let fill = |r, c| rgb(table.cell(r, c).unwrap().fill.as_ref());
    assert_eq!(
        fill(0, 0),
        Some((0.0, 0.0, 1.0)),
        "the corner belongs to the header row"
    );
    assert_eq!(fill(1, 0), Some((0.0, 1.0, 0.0)), "header column");
    assert_eq!(fill(1, 1), Some((1.0, 1.0, 0.0)), "own cell style");
    assert_eq!(fill(1, 2), None, "first body row is not banded");
    assert_eq!(
        fill(2, 1),
        Some((0.9, 0.9, 0.9)),
        "a style with nothing to inherit: banded"
    );
    assert_eq!(
        fill(2, 2),
        Some((0.0, 1.0, 0.0)),
        "an inherited fill other than the area's covers the band"
    );
    assert_eq!(
        table.cell(0, 2).unwrap().text_style.size,
        Some(30.0),
        "header row text"
    );
    assert_eq!(
        table.cell(0, 2).unwrap().alignment,
        Some(keynote::Alignment::Center)
    );
    assert_eq!(table.cell(1, 2).unwrap().text_style.size, None);
    assert_eq!(table.style.row_heights, vec![20.0, 20.0, 40.0]);
    assert_eq!(table.style.column_widths, vec![80.0, 50.0, 50.0]);
    let frame = table.frame.unwrap();
    assert_eq!(
        format!("{} {} {} {}", frame.x, frame.y, frame.width, frame.height),
        "10 20 500 400",
        "the drawable's frame, as stored"
    );
    assert!(table.style.natural_size, "drawn at the stored sizes");
}

#[test]
fn iwa_grid_lines_come_from_the_table_style_and_custom_strokes() {
    let table = styled_table();
    let lines = table.style.lines.as_ref().unwrap();
    let width = |s: Option<&Stroke>| s.map(|s| s.width);
    assert_eq!(width(lines.horizontal(0, 1)), Some(2.0), "header row border");
    assert_eq!(width(lines.horizontal(1, 1)), Some(1.0), "header row separator");
    assert_eq!(width(lines.vertical(0, 1)), Some(3.0), "header column border");
    assert_eq!(width(lines.vertical(1, 1)), Some(4.0), "header column separator");
    assert_eq!(width(lines.horizontal(3, 1)), Some(5.0), "body bottom border");
    assert_eq!(width(lines.vertical(3, 1)), Some(6.0), "body right border");
    assert_eq!(width(lines.horizontal(2, 1)), Some(7.0), "body row line");
    assert_eq!(width(lines.vertical(2, 1)), Some(8.0), "body column line");
    assert_eq!(
        width(lines.vertical(1, 0)),
        None,
        "inside the header row: unknown role"
    );
    let custom = lines.horizontal(2, 2).unwrap();
    assert_eq!(custom.width, 1.0);
    assert_eq!(custom.dashes.len(), 2, "dotted");
}

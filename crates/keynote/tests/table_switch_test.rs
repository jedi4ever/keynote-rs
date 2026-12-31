//! Keynote 6+ table style switches (varints in the table style's properties) that hide
//! grid lines whose strokes are stored.

#[allow(dead_code)] // shared builders; this test uses two of them
mod table_parts;

use keynote::Table;
use table_parts::styled::styled_table_with;
use table_parts::table_style_with;

fn width(table: &Table, horizontal: bool, line: usize, at: usize) -> Option<f64> {
    let lines = table.style.lines.as_ref().unwrap();
    if horizontal {
        lines.horizontal(line, at)
    } else {
        lines.vertical(line, at)
    }
    .map(|s| s.width)
}

#[test]
fn table_style_switches_hide_lines() {
    let on = styled_table_with(&table_style_with(&[(33, 1), (34, 1), (38, 1), (43, 1), (44, 1)]));
    assert_eq!(width(&on, true, 2, 0), Some(9.0), "header column line (53)");
    assert_eq!(width(&on, false, 2, 1), Some(8.0), "body column line");
    // 33 = 0: no body column lines; 34 = 0: no body row lines; 38 = 0: no outline;
    // 43 / 44 = 0: no lines between header column cells. Separators stay.
    let off = styled_table_with(&table_style_with(&[(33, 0), (34, 0), (38, 0), (43, 0), (44, 0)]));
    assert_eq!(width(&off, false, 2, 1), None, "body column line");
    assert_eq!(width(&off, true, 2, 1), None, "body row line");
    assert_eq!(width(&off, true, 3, 1), None, "bottom border");
    assert_eq!(width(&off, true, 0, 1), None, "top border of the header row");
    assert_eq!(width(&off, false, 0, 1), None, "left border of the header column");
    assert_eq!(width(&off, true, 2, 0), None, "header column line");
    assert_eq!(width(&off, true, 1, 1), Some(1.0), "header row separator");
    assert_eq!(width(&off, false, 1, 1), Some(4.0), "header column separator");
    assert_eq!(
        width(&off, true, 2, 2),
        Some(1.0),
        "custom strokes are drawn whatever the switches"
    );
}

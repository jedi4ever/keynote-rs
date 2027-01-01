use keynote::{Cell, CellValue, Color, Frame, GridLines, Stroke, Table, TableStyle};
use pptx_writer::{Fill, Item};

use super::table;
use crate::context::testing::with_context;

fn stroke(width: f64) -> Stroke {
    Stroke {
        color: Color {
            red: 1.0,
            alpha: 1.0,
            ..Color::default()
        },
        width,
        dashes: vec![],
        round: false,
        start: None,
        end: None,
    }
}

/// 2 x 3: the first row's first two cells merged; the middle cell of row 2 yellow.
fn grid() -> Table {
    let text = |s: &str| Cell::new(CellValue::Text(s.into()));
    let mut yellow = text("1,1");
    yellow.fill = Some(keynote::Fill::Color(Color {
        red: 1.0,
        green: 1.0,
        alpha: 1.0,
        ..Color::default()
    }));
    let cells = vec![
        Cell::spanning(CellValue::Text("merged".into()), 1, 2),
        Cell::new(CellValue::Covered),
        text("0,2"),
        text("1,0"),
        yellow,
        text("1,2"),
    ];
    let mut lines = GridLines::new(2, 3);
    lines.set_horizontal(2, 1, Some(stroke(3.0)));
    lines.set_vertical(1, 1, Some(stroke(1.0)));
    let style = TableStyle {
        column_widths: vec![100.0, 50.0, 80.0],
        row_heights: vec![30.0, 40.0],
        lines: Some(lines),
        ..TableStyle::default()
    };
    Table {
        rows: 2,
        columns: 3,
        cells,
        frame: Some(Frame {
            x: 10.0,
            y: 20.0,
            width: 1.0,
            height: 1.0,
        }),
        style,
        name: None,
        name_shown: None,
    }
}

#[test]
fn the_grid_keeps_its_stored_sizes_merges_text_and_fills() {
    let Some(Item::Table(t)) = with_context(|cx| table(&grid(), cx)) else {
        panic!()
    };
    let widths: Vec<f64> = t.columns().iter().map(|w| w.to_points()).collect();
    assert_eq!(format!("{widths:?}"), "[100.0, 50.0, 80.0]");
    assert_eq!(
        format!("{:?}", t.rows().iter().map(|h| h.to_points()).collect::<Vec<_>>()),
        "[30.0, 40.0]"
    );
    assert_eq!((t.x.to_points(), t.y.to_points()), (10.0, 20.0));
    let first = t.cell(0, 0).unwrap();
    assert_eq!(first.text.paragraphs[0].runs[0].text, "merged");
    assert_eq!(first.text.paragraphs[0].runs[0].size, Some(14.0));
    assert!(matches!(t.cell(1, 1).unwrap().fill, Fill::Solid(c) if c.green == 255));
    assert!(t.cell(0, 1).is_none(), "a covered cell is left to the merge");
}

#[test]
fn both_cells_beside_a_grid_line_carry_it() {
    let Some(Item::Table(t)) = with_context(|cx| table(&grid(), cx)) else {
        panic!()
    };
    let bottom = t.cell(1, 1).unwrap().borders.bottom.as_ref().unwrap();
    assert_eq!(bottom.width.get(), 3 * 12_700);
    let left_of_middle = t.cell(1, 1).unwrap().borders.left.as_ref().unwrap();
    let right_of_first = t.cell(1, 0).unwrap().borders.right.as_ref().unwrap();
    assert_eq!(
        (left_of_middle.width.get(), right_of_first.width.get()),
        (12_700, 12_700)
    );
    assert!(t.cell(1, 2).unwrap().borders.top.is_none());
}

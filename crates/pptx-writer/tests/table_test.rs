//! Tables: grid, merged ranges, cell fills, per-side borders and cell text.
mod support;

use pptx_writer::{Anchor, Color, Error, Fill, Line, Paragraph, Presentation, Run, Slide, Table, TextBody};
use support::{pt, Element, Package};

fn grid() -> Table {
    let mut t = Table::new(pt(200.0), pt(200.0), vec![pt(400.0); 3], vec![pt(150.0); 3]);
    for r in 0..3 {
        for c in 0..3 {
            let text =
                TextBody::new().paragraph(Paragraph::new().run(Run::new(format!("{r},{c}")).size(24.0)));
            t.cell_mut(r, c).unwrap().text = text;
        }
    }
    t
}

fn written(t: Table) -> Element {
    let mut deck = Presentation::new(pt(1920.0), pt(1080.0));
    let mut slide = Slide::new();
    slide.push(t);
    deck.push(slide);
    Package::read(&deck.to_bytes().unwrap())
        .slide(1)
        .find("p:graphicFrame")
        .clone()
}

fn cells(frame: &Element) -> Vec<Vec<Element>> {
    frame
        .all("a:tr")
        .iter()
        .map(|tr| tr.all("a:tc").into_iter().cloned().collect())
        .collect()
}

#[test]
fn the_grid_has_its_column_widths_row_heights_and_frame() {
    let frame = written(grid());
    let widths: Vec<i64> = frame.all("a:gridCol").iter().map(|c| c.int("w")).collect();
    assert_eq!(widths, [400 * 12_700; 3]);
    let heights: Vec<i64> = frame.all("a:tr").iter().map(|r| r.int("h")).collect();
    assert_eq!(heights, [150 * 12_700; 3]);
    let ext = frame.find("p:xfrm").find("a:ext");
    assert_eq!((ext.int("cx"), ext.int("cy")), (1200 * 12_700, 450 * 12_700));
    assert_eq!(cells(&frame)[1][2].find("a:t").text(), "1,2");
    assert_eq!(cells(&frame)[1][2].find("a:rPr").at("sz"), "2400");
}

#[test]
fn a_merged_range_spans_and_covers_its_cells() {
    let mut t = grid();
    t.merge(0, 0, 1, 2).unwrap();
    t.merge(1, 2, 2, 1).unwrap();
    let rows = cells(&written(t));
    assert_eq!(rows[0][0].attr("gridSpan"), Some("2"));
    assert_eq!(rows[0][1].attr("hMerge"), Some("1"));
    assert_eq!(rows[0][1].text(), "", "a covered cell shows no text");
    assert_eq!(rows[1][2].attr("rowSpan"), Some("2"));
    assert_eq!(rows[2][2].attr("vMerge"), Some("1"));
    assert!(
        rows.iter().all(|r| r.len() == 3),
        "every row keeps one cell per column"
    );
}

#[test]
fn merges_that_leave_the_grid_or_overlap_are_refused() {
    let mut t = grid();
    assert!(matches!(t.merge(2, 2, 2, 1), Err(Error::Merge { .. })));
    assert!(matches!(t.merge(0, 0, 0, 1), Err(Error::Merge { .. })));
    t.merge(0, 0, 2, 2).unwrap();
    let err = t.merge(1, 1, 2, 2).unwrap_err();
    assert!(err.to_string().contains("overlaps"), "{err}");
    assert!(t.cell_mut(3, 0).is_none());
}

#[test]
fn cells_keep_fill_borders_anchor_and_margins() {
    let mut t = grid();
    t.cell_mut(1, 1).unwrap().fill = Fill::solid(Color::rgb(255, 255, 0));
    let cell = t.cell_mut(2, 2).unwrap();
    cell.borders.bottom = Some(Line::new(pt(8.0), Color::rgb(255, 0, 0)));
    cell.borders.left = Some(Line::new(pt(8.0), Color::rgb(0, 0, 255)));
    cell.anchor = Anchor::Bottom;
    cell.text.insets = pptx_writer::Insets::new(pt(4.0), pt(2.0), pt(4.0), pt(2.0));
    let rows = cells(&written(t));
    let yellow = rows[1][1].find("a:tcPr");
    assert_eq!(yellow.find("a:solidFill").find("a:srgbClr").at("val"), "FFFF00");
    let corner = rows[2][2].find("a:tcPr");
    assert_eq!(
        corner.child_names(),
        ["a:lnL", "a:lnR", "a:lnT", "a:lnB", "a:noFill"]
    );
    assert_eq!(corner.find("a:lnB").int("w"), 8 * 12_700);
    assert_eq!(corner.find("a:lnB").find("a:srgbClr").at("val"), "FF0000");
    assert_eq!(corner.find("a:lnL").find("a:srgbClr").at("val"), "0000FF");
    assert!(corner.find("a:lnT").has("a:noFill"));
    assert_eq!(
        (corner.at("anchor"), corner.int("marL"), corner.int("marT")),
        ("b", 4 * 12_700, 2 * 12_700)
    );
}

#[test]
fn an_empty_cell_still_has_a_paragraph() {
    let t = Table::new(pt(0.0), pt(0.0), vec![pt(10.0)], vec![pt(10.0)]);
    let frame = written(t);
    assert_eq!(frame.find("a:tc").find("a:txBody").all("a:p").len(), 1);
}

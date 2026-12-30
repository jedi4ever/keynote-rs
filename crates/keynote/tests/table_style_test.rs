mod table_parts;

use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};
use keynote::{open_bytes, Color, Fill, Stroke, Table};
use table_parts::{cell_style, fill, record_with_style, reference, stroke, table_style};

/// A 3 x 3 Keynote 6 table: one header row and column, a styled cell at (1, 1), banded
/// rows, table-style strokes and one custom stroke on top of cell (2, 2).
fn styled_table() -> Table {
    let mut w = IwaWriter::new();
    let mut add = |id: u64, type_id: u32, payload: &ProtoWriter| {
        w.object(&ArchiveSpec {
            identifier: id,
            messages: vec![(type_id, payload.finish())],
            references: vec![],
        });
    };
    add(1, 1, ProtoWriter::new().message(2, &reference(2)));
    let mut tree = ProtoWriter::new();
    tree.message(2, &reference(3));
    add(2, 2, ProtoWriter::new().message(3, &tree));
    add(3, 4, ProtoWriter::new().message(2, &reference(10)));
    add(10, 5, ProtoWriter::new().message(7, &reference(20)));
    add(20, 6000, ProtoWriter::new().message(2, &reference(21)));
    // Data store: row headers (1) {2: bucket 24}, column headers (2) bucket 25,
    // tiles (3), style table (5) -> 23.
    let mut tile_ref = ProtoWriter::new();
    tile_ref.varint(1, 0).message(2, &reference(22));
    let mut row_headers = ProtoWriter::new();
    row_headers.varint(1, 1).message(2, &reference(24));
    let mut data = ProtoWriter::new();
    data.message(1, &row_headers)
        .message(2, &reference(25))
        .message(3, ProtoWriter::new().message(1, &tile_ref))
        .message(5, &reference(23));
    add(30, 6003, &table_style());
    let mut model = ProtoWriter::new();
    model
        .message(3, &reference(30))
        .message(4, &data)
        .varint(6, 3)
        .varint(7, 3);
    model.varint(9, 1).varint(10, 1).varint(11, 0);
    model.fixed64(16, 20f64.to_bits()).fixed64(17, 50f64.to_bits());
    model
        .message(18, &reference(31))
        .message(19, &reference(32))
        .message(20, &reference(33));
    model.message(49, &reference(40)).message(25, &reference(35));
    // Header row text: paragraph style 35, character properties 11 {3: size}, paragraph 12 {1: alignment}.
    let mut text = ProtoWriter::new();
    text.message(11, ProtoWriter::new().fixed32(3, 30f32.to_bits()))
        .message(12, ProtoWriter::new().varint(1, 2));
    add(35, 2022, &text);
    add(21, 6001, &model);
    add(31, 6004, &cell_style(&ProtoWriter::new(), None));
    add(
        32,
        6004,
        &cell_style(ProtoWriter::new().message(1, &fill(0.0, 0.0, 1.0)), None),
    );
    add(
        33,
        6004,
        &cell_style(ProtoWriter::new().message(1, &fill(0.0, 1.0, 0.0)), None),
    );
    add(
        34,
        6004,
        &cell_style(ProtoWriter::new().message(1, &fill(1.0, 1.0, 0.0)), Some(31)),
    );
    let mut entry = ProtoWriter::new();
    entry.varint(1, 2).varint(2, 1).message(4, &reference(34));
    add(23, 6005, ProtoWriter::new().message(3, &entry));
    // Row 1: column 1 has cell style key 2.
    let mut row = ProtoWriter::new();
    row.varint(1, 1)
        .bytes(6, &record_with_style(2))
        .bytes(7, &[0xff, 0xff, 0, 0, 0xff, 0xff]);
    add(22, 6002, ProtoWriter::new().message(5, &row));
    // Row 2 is 40 points high; column 0 is 80 points wide.
    let mut size = ProtoWriter::new();
    size.varint(1, 2).fixed32(2, 40f32.to_bits());
    add(24, 6006, ProtoWriter::new().varint(1, 1).message(2, &size));
    let mut size = ProtoWriter::new();
    size.varint(1, 0).fixed32(2, 80f32.to_bits());
    add(25, 6006, ProtoWriter::new().varint(1, 1).message(2, &size));
    // Custom strokes (6305): field 6 = top edges; layer {1: row, 2: {1 start column,
    // 2 length, 3 stroke, 4 order}}: a dotted line on top of cell (2, 2).
    let mut run = ProtoWriter::new();
    run.varint(1, 2)
        .varint(2, 1)
        .message(3, &stroke(1.0, 0, &[0.001, 2.0]))
        .varint(4, 1);
    add(41, 6306, ProtoWriter::new().varint(1, 2).message(2, &run));
    add(
        40,
        6305,
        ProtoWriter::new()
            .varint(2, 3)
            .varint(3, 3)
            .message(6, &reference(41)),
    );
    let bytes = zip_package(&[("Index/Document.iwa", &w.finish())], false);
    open_bytes(bytes).unwrap().slides()[0].tables[0].clone()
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
    assert_eq!(fill(2, 2), Some((0.9, 0.9, 0.9)), "second body row is banded");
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

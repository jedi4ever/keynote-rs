//! The styled 3 x 3 test table shared by the table style tests.

use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};
use keynote::{open_bytes, Table};

use super::{cell_style, fill, record_with_style, reference, stroke};

/// A 3 x 3 Keynote 6 table with table style `style`: one header row and column, a styled
/// cell at (1, 1), banded rows, table-style strokes and one custom stroke on top of cell
/// (2, 2).
pub fn styled_table_with(style: &ProtoWriter) -> Table {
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
    // The drawable's frame (field 1 -> 1: {1 position, 2 size}) is 500 x 400 at (10, 20),
    // larger than the stored sizes (180 x 80).
    let point = |a: f32, b: f32| {
        let mut p = ProtoWriter::new();
        p.fixed32(1, a.to_bits()).fixed32(2, b.to_bits());
        p
    };
    let mut geometry = ProtoWriter::new();
    geometry
        .message(1, &point(10.0, 20.0))
        .message(2, &point(500.0, 400.0));
    let mut info = ProtoWriter::new();
    info.message(1, ProtoWriter::new().message(1, &geometry))
        .message(2, &reference(21));
    add(20, 6000, &info);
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
    add(30, 6003, style);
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
    for (id, rgb, parent) in [
        (32, (0.0, 0.0, 1.0), None),
        (33, (0.0, 1.0, 0.0), None),
        (34, (1.0, 1.0, 0.0), Some(31)),
    ] {
        let mut props = ProtoWriter::new();
        props.message(1, &fill(rgb.0, rgb.1, rgb.2));
        add(id, 6004, &cell_style(&props, parent));
    }
    let mut entry = ProtoWriter::new();
    entry.varint(1, 2).varint(2, 1).message(4, &reference(34));
    // Key 3: a cell style that sets no fill itself; its parent (the header column's) does.
    // Key 4: a cell style whose parent is the body's, without a fill.
    add(36, 6004, &cell_style(&ProtoWriter::new(), Some(33)));
    add(37, 6004, &cell_style(&ProtoWriter::new(), Some(31)));
    let mut inherits = ProtoWriter::new();
    inherits.varint(1, 3).varint(2, 1).message(4, &reference(36));
    let mut body = ProtoWriter::new();
    body.varint(1, 4).varint(2, 1).message(4, &reference(37));
    let mut list = ProtoWriter::new();
    list.message(3, &entry).message(3, &inherits).message(3, &body);
    add(23, 6005, &list);
    // Row 1: column 1 has cell style key 2; row 2: column 1 key 4, column 2 key 3.
    let mut row = ProtoWriter::new();
    row.varint(1, 1)
        .bytes(6, &record_with_style(2))
        .bytes(7, &[0xff, 0xff, 0, 0, 0xff, 0xff]);
    let mut records = record_with_style(4);
    records.extend(record_with_style(3));
    let mut row2 = ProtoWriter::new();
    row2.varint(1, 2)
        .bytes(6, &records)
        .bytes(7, &[0xff, 0xff, 0, 0, 16, 0]);
    add(22, 6002, ProtoWriter::new().message(5, &row).message(5, &row2));
    // Row 2 is 40 points high; column 0 is 80 points wide.
    let mut size = ProtoWriter::new();
    size.varint(1, 2).fixed32(2, 40f32.to_bits());
    add(24, 6006, ProtoWriter::new().varint(1, 1).message(2, &size));
    let mut size = ProtoWriter::new();
    size.varint(1, 0).fixed32(2, 80f32.to_bits());
    add(25, 6006, ProtoWriter::new().varint(1, 1).message(2, &size));
    custom_strokes(&mut add);
    let bytes = zip_package(&[("Index/Document.iwa", &w.finish())], false);
    open_bytes(bytes).unwrap().slides()[0].tables[0].clone()
}

/// Custom strokes (6305): field 6 = top edges; layer {1: row, 2: {1 start column,
/// 2 length, 3 stroke, 4 order}}: a dotted line on top of cell (2, 2).
fn custom_strokes(add: &mut impl FnMut(u64, u32, &ProtoWriter)) {
    let mut run = ProtoWriter::new();
    run.varint(1, 2)
        .varint(2, 1)
        .message(3, &stroke(1.0, 0, &[0.001, 2.0]))
        .varint(4, 1);
    add(41, 6306, ProtoWriter::new().varint(1, 2).message(2, &run));
    let mut sidecar = ProtoWriter::new();
    sidecar.varint(2, 3).varint(3, 3).message(6, &reference(41));
    add(40, 6305, &sidecar);
}

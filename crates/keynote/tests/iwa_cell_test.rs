//! Keynote 6+ table cells: rich text (record type 9, rich id -> data store field 17 ->
//! payload 6218 -> text storage 2001) and the cell style's vertical alignment and padding.

#[allow(dead_code)] // shared builders; this test uses two of them
mod table_parts;

use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};
use keynote::{open_bytes, Alignment, CellValue, Table, VerticalAlign};
use table_parts::{cell_style, reference};

/// `ObjectAttributeTable` `{1: {1: index, 2: ref}}*`.
fn attributes(entries: &[(u64, u64)]) -> ProtoWriter {
    let mut table = ProtoWriter::new();
    for &(index, id) in entries {
        let mut entry = ProtoWriter::new();
        entry.varint(1, index).message(2, &reference(id));
        table.message(1, &entry);
    }
    table
}

/// A v5 record: `kind`, then one 4-byte field under `flag`.
fn record(kind: u8, flag: u32, value: u32) -> Vec<u8> {
    let mut out = vec![5, kind, 0, 0, 0, 0, 0, 0];
    out.extend(flag.to_le_bytes());
    out.extend(value.to_le_bytes());
    out
}

/// A 1 x 3 table: (0, 0) rich text, (0, 1) own style (bottom, padding 1 2 3 4), (0, 2) plain;
/// the body area style is middle-aligned.
fn table() -> Table {
    let mut w = IwaWriter::new();
    let mut add = |id: u64, type_id: u32, payload: &ProtoWriter| {
        w.object(&ArchiveSpec {
            identifier: id,
            messages: vec![(type_id, payload.finish())],
            references: vec![],
        });
    };
    add(1, 1, ProtoWriter::new().message(2, &reference(2)));
    add(
        2,
        2,
        ProtoWriter::new().message(3, ProtoWriter::new().message(2, &reference(3))),
    );
    add(3, 4, ProtoWriter::new().message(2, &reference(10)));
    add(10, 5, ProtoWriter::new().message(7, &reference(20)));
    add(20, 6000, ProtoWriter::new().message(2, &reference(21)));
    let mut tile_ref = ProtoWriter::new();
    tile_ref.varint(1, 0).message(2, &reference(22));
    let mut data = ProtoWriter::new();
    data.message(3, ProtoWriter::new().message(1, &tile_ref))
        .message(5, &reference(23))
        .message(17, &reference(24));
    let mut model = ProtoWriter::new();
    model
        .message(4, &data)
        .varint(6, 1)
        .varint(7, 3)
        .message(18, &reference(31));
    add(21, 6001, &model);
    add(31, 6004, &cell_style(ProtoWriter::new().varint(8, 1), None));
    let mut padding = ProtoWriter::new();
    for (field, value) in [(1, 1f32), (2, 2.0), (3, 3.0), (4, 4.0)] {
        padding.fixed32(field, value.to_bits());
    }
    let own = cell_style(ProtoWriter::new().varint(8, 2).message(9, &padding), Some(31));
    add(32, 6004, &own);
    let mut style_entry = ProtoWriter::new();
    style_entry.varint(1, 1).varint(2, 1).message(4, &reference(32));
    add(23, 6005, ProtoWriter::new().varint(1, 4).message(3, &style_entry));
    // Rich text list (type 8): entry {1: key, 2: refcount, 9: payload}; payload {1: storage}.
    let mut rich_entry = ProtoWriter::new();
    rich_entry.varint(1, 1).varint(2, 1).message(9, &reference(50));
    add(24, 6005, ProtoWriter::new().varint(1, 8).message(3, &rich_entry));
    add(50, 6218, ProtoWriter::new().message(1, &reference(51)));
    let mut storage = ProtoWriter::new();
    storage
        .string(3, "Big small\nSecond")
        .message(5, &attributes(&[(0, 60)]))
        .message(8, &attributes(&[(0, 61), (4, 62)]));
    add(51, 2001, &storage);
    add(
        60,
        2022,
        ProtoWriter::new().message(12, ProtoWriter::new().varint(1, 2)),
    );
    let mut big = ProtoWriter::new();
    big.varint(1, 1).fixed32(3, 30f32.to_bits());
    add(61, 2021, ProtoWriter::new().message(11, &big));
    add(
        62,
        2021,
        ProtoWriter::new().message(11, ProtoWriter::new().fixed32(3, 12f32.to_bits())),
    );
    let mut records = record(9, 0x10, 1);
    records.extend(record(0, 0x20, 1));
    let mut row = ProtoWriter::new();
    row.varint(1, 0)
        .bytes(6, &records)
        .bytes(7, &[0, 0, 16, 0, 0xff, 0xff]);
    add(22, 6002, ProtoWriter::new().message(5, &row));
    let bytes = zip_package(&[("Index/Document.iwa", &w.finish())], false);
    open_bytes(bytes).unwrap().slides()[0].tables[0].clone()
}

#[test]
fn rich_text_cells_keep_runs_and_paragraphs() {
    let table = table();
    let cell = table.cell(0, 0).unwrap();
    assert_eq!(
        cell.value,
        CellValue::Text("Big small\nSecond".to_owned()),
        "plain value"
    );
    assert_eq!(cell.paragraphs.len(), 2, "{:?}", cell.paragraphs);
    let first = &cell.paragraphs[0];
    assert_eq!(first.alignment, Some(Alignment::Center));
    assert_eq!(first.runs.len(), 2, "{:?}", first.runs);
    assert_eq!(
        (first.runs[0].text.as_str(), first.runs[0].style.bold),
        ("Big ", Some(true))
    );
    assert_eq!(first.runs[0].style.size, Some(30.0));
    assert_eq!(
        (first.runs[1].text.as_str(), first.runs[1].style.size),
        ("small", Some(12.0))
    );
    assert_eq!(cell.paragraphs[1].text(), "Second");
}

#[test]
fn cells_take_vertical_alignment_and_padding_from_their_style() {
    let table = table();
    let own = table.cell(0, 1).unwrap();
    assert_eq!(own.vertical, Some(VerticalAlign::Bottom));
    assert_eq!(
        own.padding.map(|p| format!("{p:?}")),
        Some("[1.0, 2.0, 3.0, 4.0]".to_owned())
    );
    let plain = table.cell(0, 2).unwrap();
    assert_eq!(plain.vertical, Some(VerticalAlign::Middle), "the body area's");
    assert_eq!(plain.padding, None);
    assert_eq!(plain.paragraphs, Vec::new(), "a plain value has no paragraphs");
}

//! Keynote 6+ cells: a cell's own text style (BNC flag `0x40`, pre-BNC `0x4`) and the
//! pre-BNC records of Keynote 6 tables (text, cell and text style keys).

#[allow(dead_code)] // shared builders; this test uses some of them
mod table_parts;

use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};
use keynote::{open_bytes, Alignment, CellValue, Fill, Table};
use table_parts::{cell_style, fill, reference};

/// A record: `header` (4 bytes), flags at 4-7 (pre-BNC) or 8-11 (BNC), 4-byte `words`.
fn record(header: [u8; 4], flags: u32, bnc: bool, words: &[u32]) -> Vec<u8> {
    let mut out = header.to_vec();
    if bnc {
        out.extend([0; 4]);
    }
    out.extend(flags.to_le_bytes());
    if !bnc {
        out.extend([0; 4]);
    }
    for w in words {
        out.extend(w.to_le_bytes());
    }
    out
}

fn paragraph_style(size: f32, alignment: u64) -> ProtoWriter {
    let mut text = ProtoWriter::new();
    text.message(11, ProtoWriter::new().fixed32(3, size.to_bits()))
        .message(12, ProtoWriter::new().varint(1, alignment));
    text
}

fn entry(key: u64, field: u32, value: &ProtoWriter) -> ProtoWriter {
    let mut e = ProtoWriter::new();
    e.varint(1, key).varint(2, 1).message(field, value);
    e
}

/// A 2 x 2 table: row 0 BNC (own text style, then none), row 1 pre-BNC (a version 4 text
/// record with cell and text style keys, a version 3 empty record).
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
        .message(4, &reference(23))
        .message(5, &reference(24));
    let mut model = ProtoWriter::new();
    model
        .message(4, &data)
        .varint(6, 2)
        .varint(7, 2)
        .message(24, &reference(30));
    add(21, 6001, &model);
    add(30, 2022, &paragraph_style(30.0, 0));
    add(31, 2022, &paragraph_style(12.0, 1));
    add(
        32,
        6004,
        &cell_style(ProtoWriter::new().message(1, &fill(1.0, 0.0, 0.0)), None),
    );
    let mut strings = ProtoWriter::new();
    let mut one = ProtoWriter::new();
    one.varint(1, 1).varint(2, 1).string(3, "one");
    let mut two = ProtoWriter::new();
    two.varint(1, 2).varint(2, 1).string(3, "two");
    strings.varint(1, 1).message(3, &one).message(3, &two);
    add(23, 6005, &strings);
    let mut styles = ProtoWriter::new();
    styles
        .varint(1, 4)
        .message(3, &entry(5, 4, &reference(31)))
        .message(3, &entry(6, 4, &reference(32)));
    add(24, 6005, &styles);
    // Row 0 (BNC): string key 1 (0x8) + text style key 5 (0x40); string key 2 alone.
    let mut bnc = record([5, 3, 0, 0], 0x48, true, &[1, 5]);
    let second = bnc.len();
    bnc.extend(record([5, 3, 0, 0], 0x8, true, &[2]));
    let mut row0 = ProtoWriter::new();
    let offsets = [0u16, u16::try_from(second).unwrap()];
    row0.varint(1, 0).bytes(6, &bnc).bytes(
        7,
        &offsets.iter().flat_map(|o| o.to_le_bytes()).collect::<Vec<_>>(),
    );
    // Row 1 (pre-BNC): version 4 text, cell style 6, text style 5, 0x10, string key 2;
    // version 3 empty with cell style 6.
    let mut old = record([4, 3, 0, 0], 0x96, false, &[6, 5, 1, 2]);
    let second = old.len();
    old.extend(record([3, 0, 0, 0xff], 0x2, false, &[6]));
    let mut row1 = ProtoWriter::new();
    let offsets = [0u16, u16::try_from(second).unwrap()];
    row1.varint(1, 1).bytes(3, &old).bytes(
        4,
        &offsets.iter().flat_map(|o| o.to_le_bytes()).collect::<Vec<_>>(),
    );
    add(22, 6002, ProtoWriter::new().message(5, &row0).message(5, &row1));
    let bytes = zip_package(&[("Index/Document.iwa", &w.finish())], false);
    open_bytes(bytes).unwrap().slides()[0].tables[0].clone()
}

#[test]
fn a_cell_own_text_style_wins_over_its_area() {
    let table = table();
    let own = table.cell(0, 0).unwrap();
    assert_eq!(own.value, CellValue::Text("one".to_owned()));
    assert_eq!(
        (own.text_style.size, own.alignment),
        (Some(12.0), Some(Alignment::Right))
    );
    let area = table.cell(0, 1).unwrap();
    assert_eq!(
        (area.text_style.size, area.alignment),
        (Some(30.0), Some(Alignment::Left))
    );
}

#[test]
fn pre_bnc_records_give_text_and_style_keys() {
    let table = table();
    let text = table.cell(1, 0).unwrap();
    assert_eq!(text.value, CellValue::Text("two".to_owned()));
    assert_eq!(text.text_style.size, Some(12.0), "own text style");
    assert!(
        matches!(text.fill, Some(Fill::Color(c)) if c.red > 0.9),
        "{:?}",
        text.fill
    );
    let empty = table.cell(1, 1).unwrap();
    assert_eq!(empty.value, CellValue::Empty);
    assert!(empty.fill.is_some(), "cell style of a version 3 record");
}

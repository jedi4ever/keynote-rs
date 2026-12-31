//! Keynote 6+ table extras: merged cells (model field 47), the table name (field 8), number
//! formats and controls from the data store's lists, formula cells and conditional
//! highlights (rule set key and applied rule index in the record). Layouts follow the
//! cupertino-files fixtures named in `docs/format/keynote-iwa.md`.

#[allow(dead_code)] // shared builders; this test uses some of them
mod table_parts;

use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};
use keynote::{open_bytes, CellControl, CellValue, FormatKind, Formula, Table};
use table_parts::{cell_style, fill, reference};

fn record(kind: u8, flags: u32, payload: &[u8]) -> Vec<u8> {
    let mut out = vec![5, kind, 0, 0, 0, 0, 0, 0];
    out.extend(flags.to_le_bytes());
    out.extend(payload);
    out
}

/// IEEE decimal128 with a binary significand: `significand` x 10^`exponent`.
fn decimal(significand: u128, exponent: i32) -> Vec<u8> {
    let biased = u128::try_from(exponent + 6176).unwrap();
    (significand | biased << 113).to_le_bytes().to_vec()
}

fn keys(keys: &[u32]) -> Vec<u8> {
    keys.iter().flat_map(|k| k.to_le_bytes()).collect()
}

/// Merge formula entry: columns 0-2 of row 0.
fn merge_owner() -> ProtoWriter {
    let mut span = ProtoWriter::new();
    span.varint(1, 0).varint(2, 2);
    let mut row = ProtoWriter::new();
    row.varint(1, 0);
    let mut node = ProtoWriter::new();
    node.varint(1, 67)
        .message(40, ProtoWriter::new().message(3, &span).message(4, &row));
    let mut entry = ProtoWriter::new();
    entry.varint(1, 0).message(
        2,
        ProtoWriter::new().message(1, ProtoWriter::new().message(1, &node)),
    );
    let mut list = ProtoWriter::new();
    list.varint(2, 1).message(3, &entry);
    let mut owner = ProtoWriter::new();
    owner.message(2, &list);
    owner
}

/// A data list (6005) of `kind` with entries `{1: key, field: message}`.
fn list(kind: u64, field: u32, entries: &[(u64, ProtoWriter)]) -> ProtoWriter {
    let mut l = ProtoWriter::new();
    l.varint(1, kind);
    for (key, message) in entries {
        let mut e = ProtoWriter::new();
        e.varint(1, *key).varint(2, 1).message(field, message);
        l.message(3, &e);
    }
    l
}

/// 2 x 3: row 0 = "Title" merged over three columns; row 1 = currency 1234.5 (formula,
/// rule 0 of set 1 applied), a star rating 4, and a checked checkbox.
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
        .message(11, &reference(24))
        .message(18, &reference(25))
        .message(21, &reference(26));
    let mut model = ProtoWriter::new();
    model
        .message(4, &data)
        .varint(6, 2)
        .varint(7, 3)
        .string(8, "Results")
        .message(47, &merge_owner());
    add(21, 6001, &model);
    let mut text = ProtoWriter::new();
    text.varint(1, 1).varint(2, 1).string(3, "Title");
    add(23, 6005, ProtoWriter::new().varint(1, 3).message(3, &text));
    let mut euro = ProtoWriter::new();
    euro.varint(1, 257).varint(2, 2).string(3, "EUR").varint(5, 1);
    let mut checkbox = ProtoWriter::new();
    checkbox.varint(1, 263);
    add(24, 6005, &list(2, 6, &[(1, euro), (2, checkbox)]));
    add(25, 6005, &list(9, 4, &[(1, reference(40))]));
    let mut star = ProtoWriter::new();
    star.varint(1, 6)
        .fixed64(3, 0f64.to_bits())
        .fixed64(4, 5f64.to_bits())
        .fixed64(5, 1f64.to_bits());
    let mut tick = ProtoWriter::new();
    tick.varint(1, 8);
    add(26, 6005, &list(12, 12, &[(1, star), (2, tick)]));
    let mut rule = ProtoWriter::new();
    rule.message(1, ProtoWriter::new().varint(2, 7))
        .message(2, &reference(41));
    add(40, 6010, ProtoWriter::new().varint(1, 1).message(2, &rule));
    add(
        41,
        6004,
        &cell_style(ProtoWriter::new().message(1, &fill(0.0, 1.0, 0.0)), None),
    );
    let heading = record(3, 0x8, &keys(&[1]));
    let mut payload = decimal(12_345, -1);
    payload.extend(keys(&[1, 0, 0, 1]));
    let money = record(10, 0x4381, &payload);
    let mut stars = decimal(4, 0);
    stars.extend(keys(&[1]));
    let rating = record(2, 0x401, &stars);
    let mut ticked = 1f64.to_le_bytes().to_vec();
    ticked.extend(keys(&[2, 2]));
    let tickbox = record(6, 0x0004_0402, &ticked);
    let rows = [(0u64, vec![heading]), (1, vec![money, rating, tickbox])];
    let mut tile = ProtoWriter::new();
    for (row, records) in rows {
        let mut buffer = Vec::new();
        let mut offsets = Vec::new();
        for r in &records {
            offsets.extend(u16::try_from(buffer.len()).unwrap().to_le_bytes());
            buffer.extend(r);
        }
        offsets.resize(6, 0xff);
        let mut info = ProtoWriter::new();
        info.varint(1, row).bytes(6, &buffer).bytes(7, &offsets);
        tile.message(5, &info);
    }
    add(22, 6002, &tile);
    let bytes = zip_package(&[("Index/Document.iwa", &w.finish())], false);
    open_bytes(bytes).unwrap().slides()[0].tables[0].clone()
}

#[test]
fn merged_title_spans_its_row_and_the_name_is_read() {
    let table = table();
    let title = table.cell(0, 0).unwrap();
    assert_eq!((title.row_span, title.column_span), (1, 3));
    assert_eq!(table.cell(0, 2).unwrap().value, CellValue::Covered);
    assert_eq!(table.name.as_deref(), Some("Results"));
    assert_eq!(table.name_shown, None, "Keynote 6+ visibility is not read");
}

#[test]
fn formats_controls_formulas_and_highlights() {
    let table = table();
    let money = table.cell(1, 0).unwrap();
    assert_eq!(money.format.as_ref().map(|f| f.kind), Some(FormatKind::Currency));
    assert_eq!(money.shown_text(), "€1,234.50");
    assert_eq!(money.formula, Some(Formula::Tokens));
    let green = format!("{:?}", money.fill);
    assert!(green.contains("green: 1.0"), "{green}");
    let rating = table.cell(1, 1).unwrap();
    assert_eq!(rating.control, Some(CellControl::StarRating));
    assert_eq!(rating.shown_text(), "4");
    let tick = table.cell(1, 2).unwrap();
    assert_eq!(tick.control, Some(CellControl::Checkbox));
    assert_eq!(tick.format.as_ref().map(|f| f.kind), Some(FormatKind::Checkbox));
}

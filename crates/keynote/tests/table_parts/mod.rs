//! Keynote 6+ table style builders shared by the table style tests.

pub mod styled;

use iwork_testkit::ProtoWriter;

pub fn reference(id: u64) -> ProtoWriter {
    let mut r = ProtoWriter::new();
    r.varint(1, id);
    r
}

fn color(red: f32, green: f32, blue: f32) -> ProtoWriter {
    let mut c = ProtoWriter::new();
    c.varint(1, 1)
        .fixed32(3, red.to_bits())
        .fixed32(4, green.to_bits())
        .fixed32(5, blue.to_bits())
        .fixed32(6, 1f32.to_bits());
    c
}

pub fn fill(red: f32, green: f32, blue: f32) -> ProtoWriter {
    let mut f = ProtoWriter::new();
    f.message(1, &color(red, green, blue));
    f
}

/// Stroke `{1 colour, 2 width, 6 pattern {1 type, 3 count, 4 dashes}}`.
pub fn stroke(width: f32, pattern: u64, dashes: &[f32]) -> ProtoWriter {
    let mut p = ProtoWriter::new();
    p.varint(1, pattern).varint(3, dashes.len() as u64);
    for d in dashes {
        p.fixed32(4, d.to_bits());
    }
    let mut s = ProtoWriter::new();
    s.message(1, &color(1.0, 0.0, 0.0))
        .fixed32(2, width.to_bits())
        .message(6, &p);
    s
}

/// A cell style (6004) whose properties (field 11) are `props`, parent `parent`.
pub fn cell_style(props: &ProtoWriter, parent: Option<u64>) -> ProtoWriter {
    let mut info = ProtoWriter::new();
    if let Some(p) = parent {
        info.message(3, &reference(p));
    }
    let mut s = ProtoWriter::new();
    s.message(1, &info).message(11, props);
    s
}

pub fn record_with_style(style_key: u32) -> Vec<u8> {
    let mut record = vec![5, 0, 0, 0, 0, 0, 0, 0, 0x20, 0, 0, 0];
    record.extend(style_key.to_le_bytes());
    record
}

/// The table style (6003) of the styled test table.
pub fn table_style() -> ProtoWriter {
    table_style_with(&[])
}

/// The table style of the styled test table with extra varint properties `switches`
/// (field, value) and a header column line stroke (53, 9 points).
pub fn table_style_with(switches: &[(u32, u64)]) -> ProtoWriter {
    // Table style 30: banded rows (1, 2), strokes 46 header row separator, 47 header row
    // border, 50 header column border, 51 header column separator, 58 / 59 body borders,
    // 60 / 61 body lines.
    let mut table_style = ProtoWriter::new();
    let mut props = ProtoWriter::new();
    props.varint(1, 1).message(2, &fill(0.9, 0.9, 0.9));
    for &(field, value) in switches {
        props.varint(field, value);
    }
    if !switches.is_empty() {
        props.message(53, &stroke(9.0, 1, &[]));
    }
    for (field, width) in [
        (46, 1.0),
        (47, 2.0),
        (50, 3.0),
        (51, 4.0),
        (58, 5.0),
        (59, 6.0),
        (60, 7.0),
        (61, 8.0),
    ] {
        props.message(field, &stroke(width, 1, &[]));
    }
    table_style.message(11, &props);
    table_style
}

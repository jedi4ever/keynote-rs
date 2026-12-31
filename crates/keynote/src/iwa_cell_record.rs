//! The version-5 ("BNC") cell record of Keynote 6+ table tiles (cupertino §14.2).

use crate::CellValue;

/// Optional fields in ascending flag order, with their sizes.
const FIELDS: [(u32, usize); 21] = [
    (0x1, 16),
    (0x2, 8),
    (0x4, 8),
    (0x8, 4),
    (0x10, 4),
    (0x20, 4),
    (0x40, 4),
    (0x80, 4),
    (0x100, 4),
    (0x200, 4),
    (0x400, 4),
    (0x800, 4),
    (0x1000, 4),
    (0x2000, 4),
    (0x4000, 4),
    (0x8000, 4),
    (0x0001_0000, 4),
    (0x0002_0000, 4),
    (0x0004_0000, 4),
    (0x0008_0000, 4),
    (0x0010_0000, 4),
];
const DECIMAL: u32 = 0x1;
const DOUBLE: u32 = 0x2;
const SECONDS: u32 = 0x4;
const STRING_ID: u32 = 0x8;
const RICH_ID: u32 = 0x10;
const CELL_STYLE_ID: u32 = 0x20;
const HEADER: usize = 12;

/// A decoded record: the value, or the key a text cell refers to.
#[derive(Debug, PartialEq)]
pub(crate) enum Record {
    Value(CellValue),
    /// A key into the string table.
    Text(u32),
    /// A key into the rich text table (data store field 17).
    RichText(u32),
}

/// The header flags of a well-formed version-5 record whose flagged fields are all present.
pub(crate) fn checked_flags(record: &[u8]) -> Option<u32> {
    let header = record.get(..HEADER)?;
    if header[0] != 5 {
        return None;
    }
    let flags = u32::from_le_bytes(header[8..12].try_into().ok()?);
    let known: u32 = FIELDS.iter().map(|f| f.0).sum();
    if flags & !known != 0 {
        return None;
    }
    // Every flagged field must be present: the record is at least header + their sizes.
    let length: usize = HEADER
        + FIELDS
            .iter()
            .filter(|f| flags & f.0 != 0)
            .map(|f| f.1)
            .sum::<usize>();
    (record.len() >= length).then_some(flags)
}

/// The bytes of optional field `bit` in a record checked by [`checked_flags`].
pub(crate) fn field(record: &[u8], flags: u32, bit: u32) -> Option<&[u8]> {
    let before: usize = FIELDS
        .iter()
        .take_while(|f| f.0 != bit)
        .filter(|f| flags & f.0 != 0)
        .map(|f| f.1)
        .sum();
    let size = FIELDS.iter().find(|f| f.0 == bit)?.1;
    (flags & bit != 0).then(|| &record[HEADER + before..HEADER + before + size])
}

/// The cell style key (flag `0x20`, a key into the data store's style table), if any.
pub(crate) fn cell_style_key(record: &[u8]) -> Option<u32> {
    let flags = checked_flags(record)?;
    Some(u32::from_le_bytes(
        field(record, flags, CELL_STYLE_ID)?.try_into().ok()?,
    ))
}

/// The cell style key of a pre-BNC (version 4) record: a 12-byte header with flags at 4-7;
/// only records whose flags are exactly `0x2` (a cell style key at 12-15) are read.
pub(crate) fn v4_cell_style_key(record: &[u8]) -> Option<u32> {
    let header = record.get(..HEADER)?;
    let flags = u32::from_le_bytes(header[4..8].try_into().ok()?);
    if header[0] != 4 || flags != 0x2 {
        return None;
    }
    Some(u32::from_le_bytes(
        record.get(HEADER..HEADER + 4)?.try_into().ok()?,
    ))
}

/// Decodes one record; `None` for a malformed record (short, unknown flag bits, other
/// storage version). Formula placeholders and errors are [`CellValue::Unread`].
pub(crate) fn decode(record: &[u8]) -> Option<Record> {
    let flags = checked_flags(record)?;
    let header = &record[..HEADER];
    let field = |bit: u32| field(record, flags, bit);
    let double = |bytes: &[u8]| bytes.try_into().ok().map(f64::from_le_bytes);
    let value = match header[1] {
        0 => Record::Value(CellValue::Empty),
        1 => Record::Value(CellValue::Covered),
        2 | 10 => Record::Value(CellValue::Number(decimal128(field(DECIMAL)?)?)),
        3 => Record::Text(u32::from_le_bytes(field(STRING_ID)?.try_into().ok()?)),
        5 => Record::Value(CellValue::Date(double(field(SECONDS)?)?)),
        6 => Record::Value(CellValue::Bool(double(field(DOUBLE)?)? > 0.0)),
        7 => Record::Value(CellValue::Duration(double(field(DOUBLE)?)?)),
        9 => Record::RichText(u32::from_le_bytes(field(RICH_ID)?.try_into().ok()?)),
        4 | 8 => Record::Value(CellValue::Unread),
        _ => return None,
    };
    Some(value)
}

/// IEEE 754-2008 decimal128, binary integer significand, exponent bias 6176.
#[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)] // f64 is the model's number
fn decimal128(bytes: &[u8]) -> Option<f64> {
    let bits = u128::from_le_bytes(bytes.try_into().ok()?);
    let negative = bits >> 127 == 1;
    if (bits >> 125) & 0b11 == 0b11 {
        return None; // the large-significand form is non-canonical; infinities and NaN
    }
    let exponent = ((bits >> 113) & 0x3fff) as i32 - 6176;
    let significand = bits & ((1u128 << 113) - 1);
    let value = significand as f64 * 10f64.powi(exponent);
    Some(if negative { -value } else { value })
}

#[cfg(test)]
mod tests {
    use super::{cell_style_key, decimal128, decode, v4_cell_style_key, Record};
    use crate::CellValue;

    fn record(kind: u8, flags: u32, payload: &[u8]) -> Vec<u8> {
        let mut out = vec![5, kind, 0, 0, 0, 0, 0, 0];
        out.extend(flags.to_le_bytes());
        out.extend(payload);
        out
    }

    fn decimal(significand: u128, exponent: i32) -> [u8; 16] {
        let biased = u128::try_from(exponent + 6176).unwrap();
        (significand | biased << 113).to_le_bytes()
    }

    #[test]
    fn decodes_text_number_and_bool_records() {
        // corpus: dir 8 group_complex.key, "B1": string id 2, then suggest and format ids
        let text = record(3, 0x0002_1008, &[2, 0, 0, 0, 5, 0, 0, 0, 1, 0, 0, 0]);
        assert_eq!(decode(&text), Some(Record::Text(2)));
        let number = record(2, 0x1, &decimal(125, -1));
        assert_eq!(decode(&number), Some(Record::Value(CellValue::Number(12.5))));
        let truth = record(6, 0x2, &1.0f64.to_le_bytes());
        assert_eq!(decode(&truth), Some(Record::Value(CellValue::Bool(true))));
        // a Keynote 13 deck's rich text cell (type 9, flag 0x10 = rich id 1)
        let rich = record(9, 0x10, &[1, 0, 0, 0]);
        assert_eq!(decode(&rich), Some(Record::RichText(1)));
        assert_eq!(decode(&record(9, 0, &[])), None, "rich text without its id");
        // corpus: dir 9 table-borders-colors.key, an empty cell with cell style key 2
        let styled = record(0, 0x20, &[2, 0, 0, 0]);
        assert_eq!(cell_style_key(&styled), Some(2));
        assert_eq!(cell_style_key(&text), None);
        // corpus: dir 6 table-borders-colors.key, a pre-BNC record with cell style key 2
        let old = [4, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0];
        assert_eq!(v4_cell_style_key(&old), Some(2));
        assert_eq!(v4_cell_style_key(&old[..12]), None, "key cut off");
        assert_eq!(v4_cell_style_key(&[4; 16]), None, "other flags");
    }

    #[test]
    fn rejects_malformed_records() {
        assert_eq!(decode(&record(3, 0x8, &[2, 0])), None, "string id cut short");
        assert_eq!(decode(&record(3, 0x0080_0000, &[])), None, "unknown flag");
        assert_eq!(
            decode(&[4, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
            None,
            "pre-BNC version"
        );
        assert_eq!(decode(&record(2, 0, &[])), None, "number without its value");
        assert_eq!(decimal128(&[0xff; 16]), None);
    }
}

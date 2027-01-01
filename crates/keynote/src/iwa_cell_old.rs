//! Pre-BNC cell records of Keynote 6 tables (rows without field 6; facts:
//! `docs/format/keynote-iwa.md`, "Tables"). A 12-byte header: version 4 with the cell type in
//! byte 1, or version 3 with the type in byte 2 (byte 3 is `0xff`, 0 or 5); flags (u32) in bytes
//! 4-7, a second flag word in bytes 8-11. Then 4-byte fields in ascending flag order:
//! `0x2` cell style key, `0x4` text (paragraph) style key, `0x10` a format key (or the
//! string key when `0x80` is absent), `0x80` string key (a format key in number cells),
//! `0x200` rich text key; `0x10000` carries no bytes. After them the 8-byte value of
//! number and boolean cells (`0x20`), then the second flag word's fields. Records with
//! other flags keep only a lone cell style key.

use crate::iwa_cell_record::Record;
use crate::CellValue;

const CELL_STYLE: u32 = 0x2;
const TEXT_STYLE: u32 = 0x4;
/// A key into the format list (data store field 11) next to a string key, else the string key.
const FORMAT_OR_STRING: u32 = 0x10;
const STRING: u32 = 0x80;
const RICH: u32 = 0x200;
/// Flags with a 4-byte field, ascending.
const WORDS: [u32; 5] = [CELL_STYLE, TEXT_STYLE, FORMAT_OR_STRING, STRING, RICH];
/// A flag seen with no bytes of its own.
const EMPTY_FLAG: u32 = 0x1_0000;
/// Flags seen in version-3 records whose length shows they carry no bytes.
const NO_BYTES: u32 = 0x08f0_0000;
/// The 8-byte value (a double) of number and boolean cells.
const VALUE: u32 = 0x20;
const HEADER: usize = 12;

/// What a pre-BNC record says: its value (`None` = not decoded) and its style keys.
#[derive(Debug, PartialEq, Default)]
pub(crate) struct OldRecord {
    pub(crate) value: Option<Record>,
    pub(crate) cell_style: Option<u32>,
    pub(crate) text_style: Option<u32>,
}

/// Decodes a pre-BNC record; `None` when it is not one (wrong version, short).
pub(crate) fn decode_old(record: &[u8]) -> Option<OldRecord> {
    let header = record.get(..HEADER)?;
    let kind = match (header[0], header[3]) {
        (4, _) => header[1],
        (3, _) => header[2],
        _ => return None,
    };
    let flags = u32::from_le_bytes(header[4..8].try_into().ok()?);
    let known: u32 = WORDS.iter().sum::<u32>() | EMPTY_FLAG | NO_BYTES | VALUE;
    let words = WORDS.iter().filter(|b| flags & **b != 0).count();
    let word = |bit: u32| -> Option<u32> {
        if flags & bit == 0 {
            return None;
        }
        let at = HEADER + 4 * WORDS.iter().filter(|b| **b < bit && flags & **b != 0).count();
        Some(u32::from_le_bytes(record.get(at..at + 4)?.try_into().ok()?))
    };
    // The 8-byte value follows every 4-byte field; the second flag word's fields come last.
    let value = || -> Option<f64> {
        let at = HEADER + 4 * words;
        (flags & VALUE != 0).then_some(())?;
        Some(f64::from_le_bytes(record.get(at..at + 8)?.try_into().ok()?))
    };
    let mut out = OldRecord::default();
    if flags & !known != 0 {
        // Unknown layout: only a lone cell style key (the first field) is certain.
        if flags & CELL_STYLE != 0 && flags & (CELL_STYLE - 1) == 0 {
            out.cell_style = word(CELL_STYLE);
        }
        return Some(out);
    }
    out.cell_style = word(CELL_STYLE);
    out.text_style = word(TEXT_STYLE);
    out.value = match kind {
        0 => Some(Record::Value(CellValue::Empty)),
        2 => value().map(|v| Record::Value(CellValue::Number(v))),
        // The string key: field 0x80, or 0x10 in records without 0x80 (downloaded decks).
        3 => word(STRING).or_else(|| word(FORMAT_OR_STRING)).map(Record::Text),
        6 => value().map(|v| Record::Value(CellValue::Bool(v != 0.0))),
        9 => word(RICH).map(Record::RichText),
        _ => None,
    };
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::{decode_old, OldRecord};
    use crate::iwa_cell_record::Record;
    use crate::CellValue;

    fn old(header: [u8; 4], flags: u32, second: u32, words: &[u32]) -> Vec<u8> {
        let mut out = header.to_vec();
        out.extend(flags.to_le_bytes());
        out.extend(second.to_le_bytes());
        for w in words {
            out.extend(w.to_le_bytes());
        }
        out
    }

    #[test]
    fn reads_text_rich_and_empty_records_with_their_style_keys() {
        // version 4 text: cell style 466, text style 469, 0x10 = 1, string key 53
        let text = old([4, 3, 0, 0], 0x96, 0, &[466, 469, 1, 53]);
        assert_eq!(
            decode_old(&text),
            Some(OldRecord {
                value: Some(Record::Text(53)),
                cell_style: Some(466),
                text_style: Some(469),
            })
        );
        // version 3 (type in byte 2): text style 7, 0x10, string key 2; 0x10000 has no bytes
        let v3 = old([3, 0, 3, 0xff], 0x1_0094, 0, &[7, 1, 2]);
        let read = decode_old(&v3).unwrap();
        assert_eq!((read.value, read.text_style), (Some(Record::Text(2)), Some(7)));
        let rich = old([4, 9, 0, 0], 0x284, 0, &[5, 1, 3]);
        assert_eq!(decode_old(&rich).unwrap().value, Some(Record::RichText(3)));
        // text without 0x80: text style 1, string key 4 in 0x10
        let short = old([4, 3, 0, 0], 0x14, 0, &[1, 4]);
        assert_eq!(decode_old(&short).unwrap().value, Some(Record::Text(4)));
        let empty = old([4, 0, 0, 0], 0x82, 0, &[2, 9]);
        let read = decode_old(&empty).unwrap();
        assert_eq!(
            (read.value, read.cell_style),
            (Some(Record::Value(CellValue::Empty)), Some(2))
        );
        // the record the dir 6 public deck stores: a cell style key alone
        let styled = old([4, 0, 0, 0], 0x2, 0, &[2]);
        assert_eq!(decode_old(&styled).unwrap().cell_style, Some(2));
    }

    #[test]
    fn reads_numbers_after_the_keys_and_keeps_unknown_layouts_unread() {
        // cell style 1, text style 2, format 2, then the double 1.0, then the second word's 2
        let number = old([4, 2, 0, 0], 0xa6, 0x1_0000, &[1, 2, 2, 0, 0x3ff0_0000, 2]);
        let read = decode_old(&number).unwrap();
        assert_eq!(
            (read.value, read.cell_style),
            (Some(Record::Value(CellValue::Number(1.0))), Some(1))
        );
        let truth = old([4, 6, 0, 0], 0x24, 0, &[3, 0, 0x3ff0_0000]);
        assert_eq!(
            decode_old(&truth).unwrap().value,
            Some(Record::Value(CellValue::Bool(true)))
        );
        let cut = old([4, 2, 0, 0], 0x24, 0, &[3, 0]);
        assert_eq!(decode_old(&cut).unwrap().value, None, "value cut short");
        let odd = old([3, 0, 0, 0xff], 0x0800_0042, 0, &[4]);
        assert_eq!(decode_old(&odd).unwrap().cell_style, Some(4), "a lone first key");
        assert_eq!(decode_old(&odd).unwrap().value, None);
        // version 3 with byte 3 = 5 (an own deck): rich text 110, flags without bytes
        let rich = old([3, 0, 9, 5], 0x0820_0286, 0, &[1506, 1666, 1, 110]);
        let read = decode_old(&rich).unwrap();
        assert_eq!(read.value, Some(Record::RichText(110)));
        assert_eq!((read.cell_style, read.text_style), (Some(1506), Some(1666)));
        assert_eq!(
            decode_old(&old([4, 3, 0, 0], 0x94, 0, &[1])).unwrap().value,
            None,
            "cut short"
        );
        assert_eq!(decode_old(&[5; 16]), None, "BNC record");
        assert_eq!(
            decode_old(&[2, 0, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
            None,
            "version 2"
        );
    }
}

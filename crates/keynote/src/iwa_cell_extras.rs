//! What a Keynote 6+ cell record says beyond its value (facts: `docs/format/keynote-iwa.md`,
//! "Cell formats and controls"): the key of its format by value type, its control, whether
//! it holds a formula, and its conditional rule set with the index of the rule that
//! applied. Set on the table after styling, so a highlight wins over the cell's fill.

use iwork_core::protobuf::Message;
use iwork_core::ObjectStore;

use crate::iwa_cell_record::{checked_flags, field};
use crate::iwa_media::DataMap;
use crate::{CellValue, Formula, Table};

const CONDITION_SET: u32 = 0x80;
const CONDITION_RULE: u32 = 0x100;
const FORMULA: u32 = 0x200;
const CONTROL: u32 = 0x400;
/// The rule index stored when no rule of the set applies.
const NO_RULE: u32 = 0xf;

/// The extras of one record.
#[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
pub(crate) struct Extras {
    /// Format key for the record's value type.
    pub format: Option<u32>,
    pub control: Option<u32>,
    pub formula: bool,
    /// (conditional set key, index of the rule that applied).
    pub condition: Option<(u32, u32)>,
}

fn key(record: &[u8], flags: u32, bit: u32) -> Option<u32> {
    Some(u32::from_le_bytes(field(record, flags, bit)?.try_into().ok()?))
}

/// The extras of a version-5 record; the format flag follows the value type: number 0x2000,
/// currency 0x4000, date 0x8000, duration 0x10000, text 0x20000, boolean 0x40000.
pub(crate) fn extras(record: &[u8]) -> Option<Extras> {
    let flags = checked_flags(record)?;
    let format_bit = match record.get(1)? {
        2 => 0x2000,
        10 => 0x4000,
        5 => 0x8000,
        7 => 0x10000,
        3 | 9 => 0x20000,
        6 => 0x40000,
        _ => 0,
    };
    let rule = key(record, flags, CONDITION_RULE);
    Some(Extras {
        format: (format_bit != 0)
            .then(|| key(record, flags, format_bit))
            .flatten(),
        control: key(record, flags, CONTROL),
        formula: flags & FORMULA != 0,
        condition: key(record, flags, CONDITION_SET)
            .zip(rule)
            .filter(|(_, r)| *r != NO_RULE),
    })
}

/// Sets formats, controls, formulas and conditional highlights from `extras` (row, column,
/// extras) using the lists of data store `data`.
pub(crate) fn apply(
    store: &ObjectStore,
    data: &Message<'_>,
    extras: &[(usize, usize, Extras)],
    data_map: &DataMap,
    table: &mut Table,
) {
    let lists = crate::iwa_cell_lists::CellLists::read(store, data);
    for &(row, column, extra) in extras {
        let Some(cell) = table.cells.get_mut(row * table.columns + column) else {
            continue;
        };
        if cell.value == CellValue::Covered {
            continue;
        }
        cell.format = extra.format.and_then(|k| lists.formats.get(&k).cloned());
        cell.control = extra.control.and_then(|k| lists.controls.get(&k).copied());
        if extra.formula {
            cell.formula = Some(Formula::Tokens);
        }
        if let Some((set, rule)) = extra.condition {
            let rule = lists.rule(store, set, rule);
            if let Some(fill) = rule.and_then(|r| r.0).and_then(|id| fill_of(store, id, data_map)) {
                cell.fill = Some(fill);
            }
            if let Some(color) = rule.and_then(|r| r.1).and_then(|id| text_color(store, id)) {
                cell.text_style.color = Some(color);
            }
        }
    }
}

fn fill_of(store: &ObjectStore, id: u64, data_map: &DataMap) -> Option<crate::Fill> {
    let props =
        crate::iwa_table_style::style_properties(store, Some(id), crate::iwa_table_style::CELL_STYLE_TYPE);
    let stored = props.iter().find_map(|p| p.message(1))?;
    crate::iwa_fill::fill(&stored, data_map)
}

fn text_color(store: &ObjectStore, id: u64) -> Option<crate::Color> {
    crate::iwa_text_style::paragraph_style(store, Some(id)).0.color
}

#[cfg(test)]
mod tests {
    use super::{extras, Extras};

    fn record(kind: u8, flags: u32, payload: &[u8]) -> Vec<u8> {
        let mut out = vec![5, kind, 0, 0, 0, 0, 0, 0];
        out.extend(flags.to_le_bytes());
        out.extend(payload);
        out
    }

    #[test]
    fn reads_format_control_formula_and_condition_keys() {
        // Numbers/6 cell-formats.numbers row 2 column 3: a checkbox (control 1, bool format 10).
        let mut payload = 1f64.to_le_bytes().to_vec();
        payload.extend([1, 0, 0, 0, 6, 0, 0, 0, 10, 0, 0, 0]);
        let checkbox = record(6, 0x0004_1402, &payload);
        let expected = Extras {
            format: Some(10),
            control: Some(1),
            formula: false,
            condition: None,
        };
        assert_eq!(extras(&checkbox), Some(expected));
        // A text cell under rule set 2 whose first rule applied, and one where none did.
        let applied = record(3, 0x0000_0188, &[6, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(extras(&applied).unwrap().condition, Some((2, 0)));
        let none = record(3, 0x0000_0188, &[6, 0, 0, 0, 2, 0, 0, 0, 15, 0, 0, 0]);
        assert_eq!(extras(&none).unwrap().condition, None);
        let formula = record(2, 0x0000_0201, &[0; 20]);
        assert!(extras(&formula).unwrap().formula);
    }
}

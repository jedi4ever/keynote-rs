//! The format, control and conditional-rule lists of a Keynote 6+ table's data store, and
//! the document's number symbols (facts: `docs/format/keynote-iwa.md`, "Cell formats and
//! controls"). Lists are found by their list type, not by data store field.

use std::collections::HashMap;

use iwork_core::protobuf::Message;
use iwork_core::ObjectStore;

use crate::cell_format::{CellControl, CellFormat, FormatKind, NumberLocale};
use crate::iwa_table_style::reference;

const DATA_LIST_TYPE: u32 = 6005;
const CONDITION_SET_TYPE: u32 = 6010;
const FORMAT_LIST: u64 = 2;
const CONDITION_LIST: u64 = 9;
const CONTROL_LIST: u64 = 12;

/// Formats and controls by key; conditional rule sets (6010 ids) by key.
pub(crate) struct CellLists {
    pub formats: HashMap<u32, CellFormat>,
    pub controls: HashMap<u32, CellControl>,
    pub conditions: HashMap<u32, u64>,
}

impl CellLists {
    pub(crate) fn read(store: &ObjectStore, data: &Message<'_>) -> Self {
        let locale = locale(store);
        let mut lists = Self {
            formats: HashMap::new(),
            controls: HashMap::new(),
            conditions: HashMap::new(),
        };
        for list in data.fields().iter().filter_map(|f| {
            let id = Message::parse(match f.value {
                iwork_core::protobuf::WireValue::Bytes(b) => b,
                _ => return None,
            })?
            .varint(1)?;
            store
                .get(id)
                .filter(|o| o.type_id() == Some(DATA_LIST_TYPE))?
                .message(0)
        }) {
            let entries = || {
                list.repeated_messages(3)
                    .filter_map(|e| Some((u32::try_from(e.varint(1)?).ok()?, e)))
            };
            match list.varint(1) {
                Some(FORMAT_LIST) => {
                    for (key, entry) in entries() {
                        if let Some(format) = entry.message(6).and_then(|f| format(&f, &locale)) {
                            lists.formats.entry(key).or_insert(format);
                        }
                    }
                }
                Some(CONTROL_LIST) => {
                    lists
                        .controls
                        .extend(entries().filter_map(|(k, e)| Some((k, control(&e.message(12)?)?))));
                }
                Some(CONDITION_LIST) => {
                    lists
                        .conditions
                        .extend(entries().filter_map(|(k, e)| Some((k, reference(&e, 4)?))));
                }
                _ => {}
            }
        }
        lists
    }

    /// Rule `index` of conditional set `key`: (its cell style, its paragraph style).
    pub(crate) fn rule(
        &self,
        store: &ObjectStore,
        key: u32,
        index: u32,
    ) -> Option<(Option<u64>, Option<u64>)> {
        let set = store
            .get(*self.conditions.get(&key)?)
            .filter(|o| o.type_id() == Some(CONDITION_SET_TYPE))?
            .message(0)?;
        let rule = set.repeated_messages(2).nth(usize::try_from(index).ok()?)?;
        Some((reference(&rule, 2), reference(&rule, 3)))
    }
}

/// A format message: 1 kind, 2 decimal places (253 and above: automatic), 3 currency code,
/// 5 thousands separator, 8 / 9 base and its digits, 11 fraction accuracy (signed), 14 date
/// pattern, 15 / 16 largest / smallest duration unit.
fn format(message: &Message<'_>, locale: &NumberLocale) -> Option<CellFormat> {
    let kind = match message.varint(1)? {
        256 => FormatKind::Number,
        257 => FormatKind::Currency,
        258 => FormatKind::Percentage,
        259 => FormatKind::Scientific,
        260 => FormatKind::Text,
        261 => FormatKind::Date,
        262 => FormatKind::Fraction,
        263 => FormatKind::Checkbox,
        268 => FormatKind::Duration,
        269 => FormatKind::Base,
        270 => FormatKind::Custom,
        _ => return None,
    };
    let small = |field: u32| message.varint(field).and_then(|v| u32::try_from(v).ok());
    let mut out = CellFormat::new(kind);
    out.decimals = small(2).filter(|d| *d < 253);
    out.thousands = message.varint(5) == Some(1);
    out.currency = message.string(3).map(str::to_owned);
    out.pattern = message.string(14).map(str::to_owned);
    #[allow(clippy::cast_possible_wrap)] // stored as an unsigned 32-bit two's complement
    let accuracy = small(11).map(|a| a as i32);
    out.fraction = accuracy;
    out.base = small(8).map(|b| (b, small(9).unwrap_or(0)));
    out.duration_units = small(16).zip(small(15));
    out.locale = locale.clone();
    Some(out)
}

/// A control spec: 1 kind (4 stepper, 5 slider, 6 star rating, 7 pop-up, 8 checkbox),
/// 3 / 4 / 5 minimum, maximum and step (doubles).
fn control(spec: &Message<'_>) -> Option<CellControl> {
    let number = |field: u32| crate::iwa_table_style::double(spec, field).unwrap_or(0.0);
    let (min, max, step) = (number(3), number(4), number(5));
    Some(match spec.varint(1)? {
        4 => CellControl::Stepper { min, max, step },
        5 => CellControl::Slider { min, max, step },
        6 => CellControl::StarRating,
        7 => CellControl::PopUp,
        8 => CellControl::Checkbox,
        _ => return None,
    })
}

/// The document's (object 1) number symbols in field 3 -> 1 -> 17: 32 decimal separator,
/// 33 thousands separator, 45 percent and 46 currency pattern, 48 `{1: code, 2: symbol}`.
/// Decks that store none get `en_US`'s.
pub(crate) fn locale(store: &ObjectStore) -> NumberLocale {
    let data = store
        .get(1)
        .filter(|o| o.type_id() == Some(1))
        .and_then(|o| o.message(0))
        .and_then(|d| d.message(3))
        .and_then(|s| s.message(1))
        .and_then(|l| l.message(17));
    let mut out = NumberLocale::default();
    let Some(data) = data else {
        return out;
    };
    let text = |field: u32| data.string(field).map(str::to_owned);
    out.decimal = text(32).unwrap_or(out.decimal);
    out.grouping = text(33).unwrap_or(out.grouping);
    out.percent_pattern = text(45).unwrap_or(out.percent_pattern);
    out.currency_pattern = text(46).unwrap_or(out.currency_pattern);
    out.currency_symbols = data
        .repeated_messages(48)
        .filter_map(|s| Some((s.string(1)?.to_owned(), s.string(2)?.to_owned())))
        .collect();
    out
}

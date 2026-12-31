//! A Keynote 6+ cell's own text style (facts: `docs/format/keynote-iwa.md`, "Table
//! styles"): the record's text style key (BNC flag `0x40`, pre-BNC `0x4`) names a paragraph
//! style (2022) in the data store's style table (field 5, entries `{1: key, 4: style}`, the
//! table that also holds the cell styles). It replaces the area's text style and alignment.

use std::collections::HashMap;

use iwork_core::protobuf::Message;
use iwork_core::ObjectStore;

use crate::iwa_table_style::reference;
use crate::Table;

const DATA_LIST_TYPE: u32 = 6005;
const PARAGRAPH_STYLE_TYPE: u32 = 2022;

/// The style table of data store `data`: key -> style object.
pub(crate) fn style_table(store: &ObjectStore, data: &Message<'_>) -> HashMap<u64, u64> {
    let list = reference(data, 5)
        .and_then(|id| store.get(id))
        .filter(|o| o.type_id() == Some(DATA_LIST_TYPE))
        .and_then(|o| o.message(0));
    list.iter()
        .flat_map(|l| l.repeated_messages(3).collect::<Vec<_>>())
        .filter_map(|e| Some((e.varint(1)?, reference(&e, 4)?)))
        .collect()
}

/// The cells (row, column) of `styled` whose own cell style (not a parent) stores a fill:
/// only those cover the area's fill and the banded rows.
pub(crate) fn own_fills(
    store: &ObjectStore,
    data: Option<&Message<'_>>,
    styled: &[(usize, usize, u32)],
) -> std::collections::HashSet<(usize, usize)> {
    let table = data.map(|d| style_table(store, d)).unwrap_or_default();
    styled
        .iter()
        .filter(|(.., key)| {
            let style = table.get(&u64::from(*key)).and_then(|id| store.get(*id));
            style
                .and_then(|o| o.message(0))
                .and_then(|m| m.message(11))
                .is_some_and(|p| p.message(1).is_some())
        })
        .map(|&(row, column, _)| (row, column))
        .collect()
}

/// Gives each cell in `keys` (row, column, text style key) its own text style.
pub(crate) fn apply(
    store: &ObjectStore,
    data: &Message<'_>,
    keys: &[(usize, usize, u32)],
    table: &mut Table,
) {
    if keys.is_empty() {
        return;
    }
    let styles = style_table(store, data);
    let columns = table.columns;
    for &(row, column, key) in keys {
        let Some(&id) = styles.get(&u64::from(key)) else {
            continue;
        };
        if store.get(id).and_then(|o| o.type_id()) != Some(PARAGRAPH_STYLE_TYPE) {
            continue;
        }
        let (style, alignment) = crate::iwa_text_style::paragraph_style(store, Some(id));
        if let Some(cell) = table.cells.get_mut(row * columns + column) {
            cell.text_style = style;
            cell.alignment = alignment.or(cell.alignment);
        }
    }
}

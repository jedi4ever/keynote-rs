//! Keynote 6+ table styling (facts: `docs/format/keynote-iwa.md`, "Table styles"): header
//! and footer counts, column widths and row heights, cell fills (own cell style, else the
//! area's cell style, else banded rows), the area's text style and grid lines.

use std::collections::HashMap;

use iwork_core::protobuf::{Message, WireValue};
use iwork_core::ObjectStore;

use crate::iwa_media::DataMap;
use crate::iwa_text_layout::cell_layout;
use crate::table_style::Region;
use crate::{Fill, Table};

pub(crate) const CELL_STYLE_TYPE: u32 = 6004;
pub(crate) const TABLE_STYLE_TYPE: u32 = 6003;
const HEADER_BUCKET_TYPE: u32 = 6006;
const MAX_PARENTS: usize = 16;

/// The property messages (field 11) of style `id` of `type_id` and its parents
/// (field 1 -> 3 -> 1), nearest first.
pub(crate) fn style_properties(store: &ObjectStore, id: Option<u64>, type_id: u32) -> Vec<Message<'_>> {
    let mut out = Vec::new();
    let mut next = id;
    for _ in 0..MAX_PARENTS {
        let Some(style) = next
            .and_then(|id| store.get(id))
            .filter(|o| o.type_id() == Some(type_id))
            .and_then(|o| o.message(0))
        else {
            break;
        };
        out.extend(style.message(11));
        next = style
            .message(1)
            .and_then(|i| i.message(3))
            .and_then(|r| r.varint(1));
    }
    out
}

/// The first stored fill (field `field`) along `properties`; an empty fill is "none".
fn first_fill(properties: &[Message<'_>], field: u32, data: &DataMap) -> Option<Fill> {
    let stored = properties.iter().find_map(|p| p.message(field))?;
    crate::iwa_fill::fill(&stored, data)
}

/// The last fixed64 value of `field` as a double.
pub(crate) fn double(message: &Message<'_>, field: u32) -> Option<f64> {
    message
        .fields()
        .iter()
        .rev()
        .find(|f| f.number == field)
        .and_then(|f| match f.value {
            WireValue::Fixed64(v) => Some(f64::from_bits(v)),
            _ => None,
        })
}

pub(crate) fn reference(message: &Message<'_>, field: u32) -> Option<u64> {
    message.message(field)?.varint(1)
}

/// Styles a table read from model `model`; `styled` lists (row, column, style key).
pub(crate) fn apply(
    store: &ObjectStore,
    model: &Message<'_>,
    styled: &[(usize, usize, u32)],
    data: &DataMap,
    table: &mut Table,
) {
    let count = |field: u32| {
        model
            .varint(field)
            .and_then(|n| usize::try_from(n).ok())
            .unwrap_or(0)
    };
    table.style.header_rows = count(9).min(table.rows);
    table.style.header_columns = count(10).min(table.columns);
    table.style.footer_rows = count(11).min(table.rows - table.style.header_rows);
    let store_message = model.message(4);
    let default_size = |field: u32| double(model, field).filter(|s| *s > 0.0);
    if let Some(data_store) = &store_message {
        let rows = data_store.message(1).and_then(|h| reference(&h, 2));
        let columns = reference(data_store, 2);
        table.style.row_heights = sizes(store, rows, table.rows, default_size(16));
        table.style.column_widths = sizes(store, columns, table.columns, default_size(17));
        table.style.natural_size =
            !table.style.row_heights.is_empty() && !table.style.column_widths.is_empty();
    }
    let area_fill = |field: u32| {
        let props = style_properties(store, reference(model, field), CELL_STYLE_TYPE);
        (first_fill(&props, 1, data), cell_layout(&props))
    };
    let areas = [
        (Region::Body, area_fill(18)),
        (Region::HeaderRow, area_fill(19)),
        (Region::HeaderColumn, area_fill(20)),
        (Region::Footer, area_fill(21)),
    ];
    // Area text styles (paragraph styles): 24 body, 25 header row, 26 header column, 27 footer.
    let text = |field: u32| crate::iwa_text_style::paragraph_style(store, reference(model, field));
    let texts = [
        (Region::Body, text(24)),
        (Region::HeaderRow, text(25)),
        (Region::HeaderColumn, text(26)),
        (Region::Footer, text(27)),
    ];
    let table_style = style_properties(store, reference(model, 3), TABLE_STYLE_TYPE);
    let banded = table_style.iter().find_map(|p| p.varint(1)) == Some(1);
    let band_fill = banded.then(|| first_fill(&table_style, 2, data)).flatten();
    let own = own_styles(store, store_message.as_ref(), styled);
    let own_fills = crate::iwa_cell_text_style::own_fills(store, store_message.as_ref(), styled);
    let (rows, columns, header_rows) = (table.rows, table.columns, table.style.header_rows);
    for row in 0..rows {
        for column in 0..columns {
            let region = table.style.region(row, column, rows);
            let area = areas.iter().find(|a| a.0 == region).map(|a| &a.1);
            let mut fill = area.and_then(|a| a.0.clone());
            let mut layout = area.map(|a| a.1).unwrap_or_default();
            // Banded rows: every second body row, starting with the second.
            if region == Region::Body && (row - header_rows) % 2 == 1 && band_fill.is_some() {
                fill.clone_from(&band_fill);
            }
            if let Some(props) = own.get(&(row, column)) {
                // A fill the cell's style only inherits covers the band unless it is
                // the area's own fill.
                let own_fill = first_fill(props, 1, data);
                let area_fill = area.and_then(|a| a.0.as_ref());
                if own_fills.contains(&(row, column))
                    || (own_fill.is_some() && own_fill.as_ref() != area_fill)
                {
                    fill = own_fill;
                }
                let own = cell_layout(props);
                layout = (own.0.or(layout.0), own.1.or(layout.1));
            }
            let cell = &mut table.cells[row * columns + column];
            cell.fill = fill;
            (cell.vertical, cell.padding) = layout;
            if let Some((_, (style, alignment))) = texts.iter().find(|t| t.0 == region) {
                cell.text_style.clone_from(style);
                cell.alignment = *alignment;
            }
        }
    }
    let lines = crate::iwa_table_strokes::lines(store, model, &table_style, &own, table);
    table.set_lines(lines);
}

/// Cell styles by (row, column): style key -> style table (data store field 5) entry
/// `{1: key, 4: style ref}`.
fn own_styles<'s>(
    store: &'s ObjectStore,
    data_store: Option<&Message<'_>>,
    styled: &[(usize, usize, u32)],
) -> HashMap<(usize, usize), Vec<Message<'s>>> {
    let keys = data_store
        .map(|d| crate::iwa_cell_text_style::style_table(store, d))
        .unwrap_or_default();
    styled
        .iter()
        .filter_map(|&(row, column, key)| {
            let id = keys.get(&u64::from(key))?;
            Some(((row, column), style_properties(store, Some(*id), CELL_STYLE_TYPE)))
        })
        .collect()
}

/// Sizes from a header bucket (6006) `{2: {1: index, 2: size}}`, else `default`; empty
/// when neither is stored.
fn sizes(store: &ObjectStore, bucket: Option<u64>, count: usize, default: Option<f64>) -> Vec<f64> {
    let mut out = vec![default; count];
    let entries = bucket
        .and_then(|id| store.get(id))
        .filter(|o| o.type_id() == Some(HEADER_BUCKET_TYPE))
        .and_then(|o| o.message(0));
    for entry in entries
        .iter()
        .flat_map(|b| b.repeated_messages(2).collect::<Vec<_>>())
    {
        let index = entry.varint(1).and_then(|i| usize::try_from(i).ok());
        let size = entry.float(2).map(f64::from).filter(|s| *s > 0.0);
        if let (Some(slot), Some(size)) = (index.and_then(|i| out.get_mut(i)), size) {
            *slot = Some(size);
        }
    }
    out.into_iter().collect::<Option<Vec<_>>>().unwrap_or_default()
}

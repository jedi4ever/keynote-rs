//! Keynote 6+ tables (facts: `docs/format/keynote-iwa.md`): size from the table model,
//! cells from version-5 records in the tiles, merges from the model's merge formulas.

use std::collections::HashMap;

use iwork_core::protobuf::Message;
use iwork_core::{Limits, ObjectStore};

use crate::iwa_cell_extras::Extras;
use crate::iwa_cell_record::{cell_style_key, decode, text_style_key, Record};
use crate::iwa_media::DataMap;
use crate::iwa_rich_text::RichTexts;
use crate::table::TableGrid;
use crate::{Cell, CellValue, KeynoteError, Table};

pub(crate) const TABLE_INFO_TYPE: u32 = 6000;
const TABLE_MODEL_TYPE: u32 = 6001;
const TILE_TYPE: u32 = 6002;
const DATA_LIST_TYPE: u32 = 6005;
const TILE_ROWS: usize = 256;

fn payload(store: &ObjectStore, id: u64, type_id: u32) -> Option<Message<'_>> {
    store.get(id).filter(|o| o.type_id() == Some(type_id))?.message(0)
}

fn reference(message: &Message<'_>, field: u32) -> Option<u64> {
    message.message(field)?.varint(1)
}

/// The table of a `TST.TableInfoArchive` (field 2: model); `Ok(None)` if the model is
/// missing or a stored cell does not fit the grid. Cells that cannot be decoded are unread.
pub(crate) fn read_table(
    store: &ObjectStore,
    info_id: u64,
    data_map: &DataMap,
    limits: &Limits,
) -> Result<Option<Table>, KeynoteError> {
    let model = payload(store, info_id, TABLE_INFO_TYPE)
        .and_then(|info| reference(&info, 2))
        .and_then(|model| payload(store, model, TABLE_MODEL_TYPE));
    let Some(model) = model else {
        return Ok(None);
    };
    let size = |field: u32| model.varint(field).and_then(|n| usize::try_from(n).ok());
    let (Some(rows), Some(columns)) = (size(6), size(7)) else {
        return Ok(None);
    };
    let Some(mut grid) = TableGrid::new(rows, columns, &CellValue::Empty, limits)? else {
        return Ok(None);
    };
    let Some(data) = model.message(4) else {
        let mut table = finish(grid, &model);
        crate::iwa_table_style::apply(store, &model, &[], data_map, &mut table);
        table.name = model.string(8).map(str::to_owned);
        return Ok(Some(table));
    };
    let mut styled = Vec::new();
    let mut text_styled = Vec::new();
    let mut extras = Vec::new();
    let strings = string_table(store, reference(&data, 4));
    let rich = RichTexts::new(store, reference(&data, 17));
    let tiles = data
        .message(3)
        .into_iter()
        .flat_map(|t| t.repeated_messages(1).collect::<Vec<_>>());
    for tile_ref in tiles {
        let (Some(tile_id), Some(object)) = (tile_ref.varint(1), reference(&tile_ref, 2)) else {
            continue;
        };
        let Some(tile) = payload(store, object, TILE_TYPE) else {
            continue;
        };
        for row_info in tile.repeated_messages(5) {
            let row = usize::try_from(tile_id)
                .ok()
                .and_then(|t| t.checked_mul(TILE_ROWS));
            let row = row.and_then(|r| r.checked_add(usize::try_from(row_info.varint(1)?).ok()?));
            let Some(row) = row else {
                return Ok(None);
            };
            let texts = (&strings, &rich);
            let found = (&mut styled, &mut text_styled, &mut extras);
            if place_row(&mut grid, row, &row_info, texts, found).is_none() {
                return Ok(None);
            }
        }
    }
    let mut table = finish(grid, &model);
    crate::iwa_table_style::apply(store, &model, &styled, data_map, &mut table);
    crate::iwa_cell_text_style::apply(store, &data, &text_styled, &mut table);
    crate::iwa_cell_extras::apply(store, &data, &extras, data_map, &mut table);
    table.name = model.string(8).map(str::to_owned);
    Ok(Some(table))
}

/// Where `place_row` puts the cell style keys, the text style keys and the extras it finds.
type Found<'a> = (
    &'a mut Vec<(usize, usize, u32)>,
    &'a mut Vec<(usize, usize, u32)>,
    &'a mut Vec<(usize, usize, Extras)>,
);

/// The table with the model's merges spanned (a range that does not fit is skipped).
fn finish(mut grid: TableGrid, model: &Message<'_>) -> Table {
    for (row, column, row_span, column_span) in crate::iwa_table_merge::merges(model) {
        let _ = grid.merge(row, column, row_span, column_span);
    }
    grid.finish()
}

/// `TableDataList` entries `{key = 1, string = 3}`.
fn string_table(store: &ObjectStore, list: Option<u64>) -> HashMap<u64, String> {
    let entries = list.and_then(|id| payload(store, id, DATA_LIST_TYPE));
    let entries = entries
        .into_iter()
        .flat_map(|l| l.repeated_messages(3).collect::<Vec<_>>());
    entries
        .filter_map(|e| Some((e.varint(1)?, e.string(3)?.to_owned())))
        .collect()
}

/// The records of one row: (column, bytes) from a buffer and signed 16-bit offsets per
/// column (-1 = no record) times `scale`; a record runs to the next larger offset.
fn row_records<'b>(buffer: &'b [u8], offsets: &[u8], scale: usize) -> Vec<(usize, &'b [u8])> {
    let starts: Vec<Option<usize>> = offsets
        .as_chunks::<2>()
        .0
        .iter()
        .map(|b| usize::try_from(i16::from_le_bytes(*b)).ok().map(|o| o * scale))
        .collect();
    let mut out = Vec::new();
    for (column, start) in starts.iter().enumerate() {
        let Some(start) = *start else {
            continue;
        };
        let end = starts[column + 1..]
            .iter()
            .flatten()
            .copied()
            .find(|e| *e > start)
            .unwrap_or(buffer.len());
        out.extend(buffer.get(start..end).map(|r| (column, r)));
    }
    out
}

/// One `TileRowInfo` (cell and text style keys go to `styled`): records in field 6, offsets
/// in field 7, times 4 when field 8 (wide offsets) is set; rows without field 6 keep
/// pre-BNC records in fields 3 / 4 (`iwa_cell_old`). `texts` are the string and rich text
/// tables; each BNC record's extras go to `extras`.
fn place_row(
    grid: &mut TableGrid,
    row: usize,
    info: &Message<'_>,
    (strings, rich): (&HashMap<u64, String>, &RichTexts<'_>),
    (styled, text_styled, extras): Found<'_>,
) -> Option<()> {
    let wide = info.varint(8).unwrap_or(0) != 0;
    let (buffer, offsets, scale, old) = match (info.bytes(6), info.bytes(7), info.bytes(3), info.bytes(4)) {
        (Some(b), Some(o), ..) => (b, o, if wide { 4 } else { 1 }, false),
        (.., Some(b), Some(o)) => (b, o, 1, true),
        _ => return grid.fill_row(row, &CellValue::Unread),
    };
    for (column, record) in row_records(buffer, offsets, scale) {
        let (value, keys) = if old {
            let read = crate::iwa_cell_old::decode_old(record).unwrap_or_default();
            (read.value, [read.cell_style, read.text_style])
        } else {
            extras.extend(crate::iwa_cell_extras::extras(record).map(|e| (row, column, e)));
            (decode(record), [cell_style_key(record), text_style_key(record)])
        };
        styled.extend(keys[0].map(|key| (row, column, key)));
        text_styled.extend(keys[1].map(|key| (row, column, key)));
        let cell = match value {
            Some(Record::Value(value)) => Cell::new(value),
            Some(Record::Text(key)) => Cell::new(
                strings
                    .get(&u64::from(key))
                    .cloned()
                    .map_or(CellValue::Unread, CellValue::Text),
            ),
            Some(Record::RichText(key)) => rich.cell(key).unwrap_or_else(|| Cell::new(CellValue::Unread)),
            None => Cell::new(CellValue::Unread),
        };
        if cell.value != CellValue::Empty {
            grid.place(row, column, cell)?;
        }
    }
    Some(())
}

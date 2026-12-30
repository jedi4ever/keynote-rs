//! Keynote 6+ tables (facts: `docs/format/keynote-iwa.md`): size from the table model,
//! cells from version-5 records in the tiles. Merges (stored as formulas) are not read yet.

use std::collections::HashMap;

use iwork_core::protobuf::Message;
use iwork_core::{Limits, ObjectStore};

use crate::iwa_cell_record::{decode, Record};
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
        return Ok(Some(grid.finish()));
    };
    let strings = string_table(store, reference(&data, 4));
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
            if place_row(&mut grid, row, &row_info, &strings).is_none() {
                return Ok(None);
            }
        }
    }
    Ok(Some(grid.finish()))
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

/// One `TileRowInfo`: records in field 6, signed 16-bit offsets per column in field 7
/// (-1 = no record), times 4 when field 8 (wide offsets) is set. Rows without field 6
/// (pre-BNC storage only) are left unread.
fn place_row(
    grid: &mut TableGrid,
    row: usize,
    info: &Message<'_>,
    strings: &HashMap<u64, String>,
) -> Option<()> {
    let (Some(buffer), Some(offsets)) = (info.bytes(6), info.bytes(7)) else {
        return grid.fill_row(row, &CellValue::Unread);
    };
    let scale = if info.varint(8).unwrap_or(0) != 0 { 4 } else { 1 };
    let starts: Vec<Option<usize>> = offsets
        .as_chunks::<2>()
        .0
        .iter()
        .map(|b| usize::try_from(i16::from_le_bytes(*b)).ok().map(|o| o * scale))
        .collect();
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
        let value = match buffer.get(start..end).and_then(decode) {
            Some(Record::Value(value)) => value,
            Some(Record::Text(key)) => strings
                .get(&u64::from(key))
                .cloned()
                .map_or(CellValue::Unread, CellValue::Text),
            None => CellValue::Unread,
        };
        if value != CellValue::Empty {
            grid.place(
                row,
                column,
                Cell {
                    value,
                    row_span: 1,
                    column_span: 1,
                },
            )?;
        }
    }
    Some(())
}

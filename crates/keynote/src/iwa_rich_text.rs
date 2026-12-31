//! Rich text cells of Keynote 6+ tables (facts: `docs/format/keynote-iwa.md`, "Tables"): the
//! data store's rich text table (field 17, a `TableDataList` of type 8) has entries
//! `{1: key, 9: payload}`; the payload (6218) references the cell's text storage (2001) in
//! field 1, read like a text box's.

use std::collections::HashMap;

use iwork_core::protobuf::Message;
use iwork_core::ObjectStore;

use crate::{Cell, CellValue, TextBlock};

const DATA_LIST_TYPE: u32 = 6005;
const PAYLOAD_TYPE: u32 = 6218;
const STORAGE_TYPE: u32 = 2001;

fn payload(store: &ObjectStore, id: u64, type_id: u32) -> Option<Message<'_>> {
    store.get(id).filter(|o| o.type_id() == Some(type_id))?.message(0)
}

/// The rich text table of one data store: key -> text storage object.
pub(crate) struct RichTexts<'s> {
    store: &'s ObjectStore,
    storages: HashMap<u64, u64>,
}

impl<'s> RichTexts<'s> {
    /// The table referenced by data store field 17 (`list`); empty without one.
    pub(crate) fn new(store: &'s ObjectStore, list: Option<u64>) -> Self {
        let entries = list.and_then(|id| payload(store, id, DATA_LIST_TYPE));
        let storages = entries
            .iter()
            .flat_map(|l| l.repeated_messages(3).collect::<Vec<_>>())
            .filter_map(|e| {
                let rich = e.message(9)?.varint(1)?;
                Some((
                    e.varint(1)?,
                    payload(store, rich, PAYLOAD_TYPE)?.message(1)?.varint(1)?,
                ))
            })
            .collect();
        Self { store, storages }
    }

    /// The cell of rich text `key`: its plain text as the value, its styled paragraphs;
    /// `None` when the key or its storage is missing.
    pub(crate) fn cell(&self, key: u32) -> Option<Cell> {
        let storage = payload(self.store, *self.storages.get(&u64::from(key))?, STORAGE_TYPE)?;
        let text = storage.string(3)?;
        // Picture labels in cells are not resolved (no data map here): they draw a dot.
        let no_data = crate::iwa_media::DataMap::default();
        let styled = crate::iwa_text_style::styled_paragraphs(self.store, &no_data, &storage, text);
        let block = TextBlock::from_styled(styled);
        let mut cell = Cell::new(CellValue::Text(block.paragraphs.join("\n")));
        cell.paragraphs = block.styled;
        Some(cell)
    }
}

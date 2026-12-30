//! Text and notes of a Keynote 6+ slide (facts: `docs/format/keynote-iwa.md`).

use iwork_core::protobuf::Message;
use iwork_core::ObjectStore;

use crate::TextBlock;

const PLACEHOLDER_TYPE: u32 = 7;
const NOTE_TYPE: u32 = 15;
const STORAGE_TYPE: u32 = 2001;
const SHAPE_TYPE: u32 = 2011;
const GROUP_TYPE: u32 = 3008;
const SLIDE_DRAWABLES_FIELD: u32 = 7;
const SLIDE_NOTE_FIELD: u32 = 27;
const NOTE_STORAGE_FIELD: u32 = 1;
const PLACEHOLDER_SHAPE_FIELD: u32 = 1;
const SHAPE_STORAGE_FIELD: u32 = 2;
const GROUP_CHILDREN_FIELD: u32 = 2;
const STORAGE_TEXT_FIELD: u32 = 3;
const MAX_GROUP_DEPTH: usize = 32;

fn reference(message: &Message<'_>, field: u32) -> Option<u64> {
    message.message(field)?.varint(1)
}

fn references(message: &Message<'_>, field: u32) -> Vec<u64> {
    message
        .repeated_messages(field)
        .filter_map(|r| r.varint(1))
        .collect()
}

fn payload(store: &ObjectStore, id: u64, type_id: u32) -> Option<Message<'_>> {
    store.get(id).filter(|o| o.type_id() == Some(type_id))?.message(0)
}

fn storage_text(store: &ObjectStore, id: u64) -> Option<TextBlock> {
    let storage = payload(store, id, STORAGE_TYPE)?;
    Some(TextBlock::from_stored_text(storage.string(STORAGE_TEXT_FIELD)?))
}

/// The slide's text blocks (visible drawables, slide field 7, in order; groups expanded)
/// and its note paragraphs (slide field 27 -> note -> storage).
pub(crate) fn slide_content(store: &ObjectStore, slide_id: u64) -> (Vec<TextBlock>, Vec<String>) {
    let Some(slide) = store.get(slide_id).and_then(|o| o.message(0)) else {
        return (Vec::new(), Vec::new());
    };
    let mut blocks = Vec::new();
    for drawable in references(&slide, SLIDE_DRAWABLES_FIELD) {
        drawable_text(store, drawable, 0, &mut blocks);
    }
    blocks.retain(|b| !b.is_empty());
    let notes = reference(&slide, SLIDE_NOTE_FIELD)
        .and_then(|note| payload(store, note, NOTE_TYPE))
        .and_then(|note| reference(&note, NOTE_STORAGE_FIELD))
        .and_then(|storage| storage_text(store, storage))
        .map(|block| block.paragraphs)
        .unwrap_or_default();
    (blocks, notes)
}

fn drawable_text(store: &ObjectStore, id: u64, depth: usize, out: &mut Vec<TextBlock>) {
    let Some(object) = store.get(id) else {
        return;
    };
    let Some(message) = object.message(0) else {
        return;
    };
    let storage = match object.type_id() {
        Some(PLACEHOLDER_TYPE) => message
            .message(PLACEHOLDER_SHAPE_FIELD)
            .and_then(|shape| reference(&shape, SHAPE_STORAGE_FIELD)),
        Some(SHAPE_TYPE) => reference(&message, SHAPE_STORAGE_FIELD),
        Some(GROUP_TYPE) if depth < MAX_GROUP_DEPTH => {
            for child in references(&message, GROUP_CHILDREN_FIELD) {
                drawable_text(store, child, depth + 1, out);
            }
            None
        }
        _ => None,
    };
    out.extend(storage.and_then(|s| storage_text(store, s)));
}

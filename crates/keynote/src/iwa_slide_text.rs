//! Text and notes of a Keynote 6+ slide (facts: `docs/format/keynote-iwa.md`).

use iwork_core::protobuf::Message;
use iwork_core::{Limits, ObjectStore};

use crate::iwa_table::{self, TABLE_INFO_TYPE};
use crate::{Comment, KeynoteError, Table, TextBlock};

const PLACEHOLDER_TYPE: u32 = 7;
const NOTE_TYPE: u32 = 15;
const STORAGE_TYPE: u32 = 2001;
const SHAPE_TYPE: u32 = 2011;
const COMMENT_TYPE: u32 = 2014;
const COMMENT_INFO_TYPE: u32 = 3056;
const AUTHOR_TYPE: u32 = 212;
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

/// What a slide holds: text blocks, note paragraphs and tables.
#[derive(Default)]
pub(crate) struct SlideContent {
    pub text: Vec<TextBlock>,
    pub notes: Vec<String>,
    pub tables: Vec<Table>,
    pub comments: Vec<Comment>,
}

struct Walk<'s> {
    store: &'s ObjectStore,
    limits: &'s Limits,
    content: SlideContent,
}

/// The slide's text blocks and tables (visible drawables, slide field 7, in order; groups
/// expanded) and its note paragraphs (slide field 27 -> note -> storage).
pub(crate) fn slide_content(
    store: &ObjectStore,
    slide_id: u64,
    limits: &Limits,
) -> Result<SlideContent, KeynoteError> {
    let Some(slide) = store.get(slide_id).and_then(|o| o.message(0)) else {
        return Ok(SlideContent::default());
    };
    let mut walk = Walk {
        store,
        limits,
        content: SlideContent::default(),
    };
    for drawable in references(&slide, SLIDE_DRAWABLES_FIELD) {
        walk.drawable(drawable, 0)?;
    }
    let mut content = walk.content;
    content.text.retain(|b| !b.is_empty());
    let notes = reference(&slide, SLIDE_NOTE_FIELD)
        .and_then(|note| payload(store, note, NOTE_TYPE))
        .and_then(|note| reference(&note, NOTE_STORAGE_FIELD))
        .and_then(|storage| storage_text(store, storage))
        .map(|block| block.paragraphs)
        .unwrap_or_default();
    content.notes = notes;
    Ok(content)
}

impl Walk<'_> {
    /// Comment field 2 -> comment info (3056) field 3 -> author (212) field 1.
    fn author(&self, comment: &Message<'_>) -> Option<String> {
        let info = payload(self.store, reference(comment, 2)?, COMMENT_INFO_TYPE)?;
        let author = payload(self.store, reference(&info, 3)?, AUTHOR_TYPE)?;
        author.string(1).map(str::to_owned)
    }

    fn drawable(&mut self, id: u64, depth: usize) -> Result<(), KeynoteError> {
        let Some(object) = self.store.get(id) else {
            return Ok(());
        };
        let Some(message) = object.message(0) else {
            return Ok(());
        };
        let storage = match object.type_id() {
            Some(PLACEHOLDER_TYPE) => message
                .message(PLACEHOLDER_SHAPE_FIELD)
                .and_then(|shape| reference(&shape, SHAPE_STORAGE_FIELD)),
            Some(SHAPE_TYPE) => reference(&message, SHAPE_STORAGE_FIELD),
            Some(GROUP_TYPE) if depth < MAX_GROUP_DEPTH => {
                for child in references(&message, GROUP_CHILDREN_FIELD) {
                    self.drawable(child, depth + 1)?;
                }
                None
            }
            Some(COMMENT_TYPE) => {
                let paragraphs = message
                    .message(PLACEHOLDER_SHAPE_FIELD)
                    .and_then(|shape| reference(&shape, SHAPE_STORAGE_FIELD))
                    .and_then(|storage| storage_text(self.store, storage))
                    .map(|block| block.paragraphs)
                    .unwrap_or_default();
                let author = self.author(&message);
                self.content.comments.push(Comment { author, paragraphs });
                None
            }
            Some(TABLE_INFO_TYPE) => {
                self.content
                    .tables
                    .extend(iwa_table::read_table(self.store, id, self.limits)?);
                None
            }
            _ => None,
        };
        self.content
            .text
            .extend(storage.and_then(|s| storage_text(self.store, s)));
        Ok(())
    }
}

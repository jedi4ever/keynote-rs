//! Text and notes of a Keynote 6+ slide (facts: `docs/format/keynote-iwa.md`).

use iwork_core::protobuf::Message;
use iwork_core::{Limits, ObjectStore};

use crate::iwa_geometry;
use crate::iwa_media::{self, DataMap, IMAGE_TYPE, MOVIE_TYPE};
use crate::iwa_shape::{LINE_TYPE, SHAPE_TYPE};
pub(crate) use crate::iwa_slide_parts::SlideContent;
use crate::iwa_slide_parts::{push_painted, reference, references};
use crate::iwa_table::{self, TABLE_INFO_TYPE};
use crate::{KeynoteError, Table, TextBlock};

pub(crate) const PLACEHOLDER_TYPE: u32 = 7;
const NOTE_TYPE: u32 = 15;
const STORAGE_TYPE: u32 = 2001;
const COMMENT_TYPE: u32 = 2014;
const GROUP_TYPE: u32 = 3008;
const SLIDE_DRAWABLES_FIELD: u32 = 7;
const SLIDE_NOTE_FIELD: u32 = 27;
const SLIDE_TITLE_FIELD: u32 = 5;
const NOTE_STORAGE_FIELD: u32 = 1;
const PLACEHOLDER_SHAPE_FIELD: u32 = 1;
const SHAPE_STORAGE_FIELD: u32 = 2;
const GROUP_CHILDREN_FIELD: u32 = 2;
const STORAGE_TEXT_FIELD: u32 = 3;
const MAX_GROUP_DEPTH: usize = 32;

fn payload(store: &ObjectStore, id: u64, type_id: u32) -> Option<Message<'_>> {
    store.get(id).filter(|o| o.type_id() == Some(type_id))?.message(0)
}

pub(crate) fn storage_text(store: &ObjectStore, data: &DataMap, id: u64) -> Option<TextBlock> {
    let storage = payload(store, id, STORAGE_TYPE)?;
    let text = storage.string(STORAGE_TEXT_FIELD)?;
    Some(TextBlock::from_styled(crate::iwa_text_style::styled_paragraphs(
        store, data, &storage, text,
    )))
}

struct Walk<'s> {
    store: &'s ObjectStore,
    limits: &'s Limits,
    data: &'s DataMap,
    content: SlideContent,
    /// The title placeholder (slide field 5).
    title: Option<u64>,
    /// Flips and turns of the groups around the current drawable, innermost last.
    turns: Vec<crate::iwa_shape_turn::Turn>,
}

/// The slide's text blocks and tables (visible drawables, slide field 7, in order; groups
/// expanded) and its note paragraphs (slide field 27 -> note -> storage). For a master,
/// `prompts_out` leaves out placeholders (their text is only a prompt).
pub(crate) fn slide_content(
    store: &ObjectStore,
    slide_id: u64,
    limits: &Limits,
    data: &DataMap,
    prompts_out: bool,
) -> Result<SlideContent, KeynoteError> {
    let Some(slide) = store.get(slide_id).and_then(|o| o.message(0)) else {
        return Ok(SlideContent::default());
    };
    let mut walk = Walk {
        store,
        limits,
        data,
        content: SlideContent::default(),
        title: reference(&slide, SLIDE_TITLE_FIELD),
        turns: Vec::new(),
    };
    let tagged = crate::iwa_slide_parts::tagged(&slide);
    for drawable in references(&slide, SLIDE_DRAWABLES_FIELD) {
        if prompts_out && crate::iwa_slide_parts::is_prompt(store, drawable, &tagged) {
            continue;
        }
        let start = walk.content.order.len();
        walk.drawable(drawable, 0, (0.0, 0.0))?;
        walk.content
            .drawn
            .push((drawable, start..walk.content.order.len()));
    }
    let mut content = walk.content;
    content.text.retain(|b| !b.is_empty());
    let note = reference(&slide, SLIDE_NOTE_FIELD).and_then(|note| payload(store, note, NOTE_TYPE));
    let storage = note.and_then(|note| reference(&note, NOTE_STORAGE_FIELD));
    let block = storage.and_then(|storage| storage_text(store, data, storage));
    content.notes = block.map(|block| block.paragraphs).unwrap_or_default();
    Ok(content)
}

impl Walk<'_> {
    /// Reads a drawable; `offset` is where the enclosing groups sit (children are relative).
    fn drawable(&mut self, id: u64, depth: usize, offset: (f64, f64)) -> Result<(), KeynoteError> {
        let Some(object) = self.store.get(id) else {
            return Ok(());
        };
        let Some(message) = object.message(0) else {
            return Ok(());
        };
        let first = self.content.order.len();
        // A placeholder (and a comment) wraps a text shape in field 1.
        let text_shape = match object.type_id() {
            Some(PLACEHOLDER_TYPE | COMMENT_TYPE) => message.message(PLACEHOLDER_SHAPE_FIELD),
            Some(SHAPE_TYPE | LINE_TYPE) => Some(message.clone()),
            _ => None,
        };
        let frame = text_shape
            .as_ref()
            .and_then(iwa_geometry::shape_frame)
            .map(|f| iwa_geometry::shifted(f, offset));
        let style = text_shape
            .as_ref()
            .and_then(|shape| crate::iwa_opacity::style_ref(shape, true));
        let opacity = crate::iwa_opacity::opacity(self.store, style);
        let layout = crate::iwa_text_layout::layout(self.store, style);
        if let (Some(kind @ (SHAPE_TYPE | LINE_TYPE | PLACEHOLDER_TYPE)), Some(shape), Some(frame)) =
            (object.type_id(), text_shape.as_ref(), frame)
        {
            let shape = crate::iwa_shape::read(self.store, shape, self.data, frame);
            push_painted(&mut self.content, &self.turns, shape, kind != PLACEHOLDER_TYPE);
        }
        let storage = match object.type_id() {
            Some(PLACEHOLDER_TYPE | SHAPE_TYPE) => text_shape
                .as_ref()
                .and_then(|shape| reference(shape, SHAPE_STORAGE_FIELD)),
            Some(GROUP_TYPE) if depth < MAX_GROUP_DEPTH => {
                let group = iwa_geometry::drawable_frame(&message).map(|g| iwa_geometry::shifted(g, offset));
                let origin = group.map_or(offset, |g| (g.x, g.y));
                let turn = group.and_then(|g| crate::iwa_shape_turn::Turn::of(&message, &g));
                self.turns.extend(turn);
                for child in references(&message, GROUP_CHILDREN_FIELD) {
                    self.drawable(child, depth + 1, origin)?;
                }
                if turn.is_some() {
                    self.turns.pop();
                }
                None
            }
            Some(COMMENT_TYPE) => {
                let note = crate::iwa_comment::note(self.store, &message, text_shape.as_ref(), frame);
                self.content.comments.push(note);
                None
            }
            Some(IMAGE_TYPE) => {
                let media = iwa_media::image(self.store, &message, self.data, offset);
                crate::iwa_slide_parts::push_media(&mut self.content, media);
                None
            }
            Some(MOVIE_TYPE) => {
                let media = iwa_media::movie(self.store, &message, self.data, offset);
                crate::iwa_slide_parts::push_media(&mut self.content, media);
                None
            }
            Some(crate::iwa_chart::CHART_TYPE) => {
                let chart = crate::iwa_chart::read(self.store, &message, self.data, offset);
                crate::iwa_slide_parts::push_chart(&mut self.content, chart);
                None
            }
            Some(TABLE_INFO_TYPE) => {
                let table = iwa_table::read_table(self.store, id, self.data, self.limits)?;
                let frame = iwa_geometry::drawable_frame(&message).map(|f| iwa_geometry::shifted(f, offset));
                if let Some(table) = table {
                    crate::iwa_slide_parts::push_table(&mut self.content, Table { frame, ..table });
                }
                None
            }
            _ => None,
        };
        let block = storage
            .and_then(|s| storage_text(self.store, self.data, s))
            .filter(|b| !b.is_empty());
        if let Some(block) = block {
            let rotation = text_shape.as_ref().map_or(0.0, crate::iwa_slide_parts::rotation);
            let block = TextBlock {
                opacity,
                layout,
                rotation,
                title: object.type_id() == Some(PLACEHOLDER_TYPE) && self.title == Some(id),
                ..block.at(frame)
            };
            crate::iwa_slide_parts::push_text(&mut self.content, block);
        }
        // Comments on the object and on its text (drawable field 6, storage field 23).
        let drawable = match object.type_id() {
            Some(PLACEHOLDER_TYPE | SHAPE_TYPE | LINE_TYPE) => {
                text_shape.and_then(|s| s.message(1)?.message(1))
            }
            Some(COMMENT_TYPE) => None,
            _ => message.message(1),
        };
        let layers = self.content.order[first..].to_vec();
        let comments = &mut self.content.comments;
        crate::iwa_comment::attached(self.store, drawable.as_ref(), storage, offset, &layers, comments);
        Ok(())
    }
}

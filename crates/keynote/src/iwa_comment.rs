//! Keynote 6+ comments (facts: `docs/format/keynote-iwa.md`, "Comments"; ADR 0043).

use iwork_core::protobuf::Message;
use iwork_core::ObjectStore;

use crate::iwa_slide_parts::reference;
use crate::{Comment, CommentAnchor, Frame, Layer, TextBlock};

const INFO_TYPE: u32 = 3056;
const AUTHOR_TYPE: u32 = 212;
const HIGHLIGHT_TYPE: u32 = 2013;
const STORAGE_TYPE: u32 = 2001;
/// Comment drawable (2014) field 2, drawable field 6, highlight (2013) field 1: the info.
const NOTE_INFO_FIELD: u32 = 2;
const DRAWABLE_COMMENT_FIELD: u32 = 6;
const HIGHLIGHT_INFO_FIELD: u32 = 1;
/// Storage field 23: `{1: {1: UTF-16 index, 2: highlight ref}}*`, an entry without a
/// reference ends the range before it (like the other attribute tables).
const STORAGE_HIGHLIGHTS_FIELD: u32 = 23;
const STORAGE_TEXT_FIELD: u32 = 3;

fn payload(store: &ObjectStore, id: u64, type_id: u32) -> Option<Message<'_>> {
    store.get(id).filter(|o| o.type_id() == Some(type_id))?.message(0)
}

/// A comment from its info (3056): 1 text, 2 {1: date, a double}, 3 author (212: 1 name,
/// 2 colour). `paragraphs` replaces the info's own text (free notes keep theirs in a storage).
fn from_info(store: &ObjectStore, id: u64, paragraphs: Option<Vec<String>>) -> Option<Comment> {
    let info = payload(store, id, INFO_TYPE)?;
    let author = reference(&info, 3).and_then(|a| payload(store, a, AUTHOR_TYPE));
    let paragraphs = paragraphs.unwrap_or_else(|| {
        let text = info.string(1).unwrap_or_default();
        TextBlock::from_stored_text(text).paragraphs
    });
    Some(Comment {
        author: author.as_ref().and_then(|a| a.string(1)).map(str::to_owned),
        paragraphs,
        date: info.message(2).and_then(|d| crate::iwa_builds::double(&d, 1)),
        color: author.and_then(|a| crate::iwa_fill::color(&a.message(2)?)),
        ..Comment::default()
    })
}

/// A free note (2014 drawable) at `frame`; its text is in the storage of its text shape
/// (shape field 2), not in the info.
pub(crate) fn note(
    store: &ObjectStore,
    message: &Message<'_>,
    shape: Option<&Message<'_>>,
    frame: Option<Frame>,
) -> Comment {
    let storage = shape.and_then(|s| reference(s, 2));
    // Only the plain text is kept: picture labels need no data here.
    let no_data = crate::iwa_media::DataMap::default();
    let paragraphs = storage.and_then(|s| crate::iwa_slide_text::storage_text(store, &no_data, s));
    let paragraphs = paragraphs.map(|block| block.paragraphs).unwrap_or_default();
    let info = reference(message, NOTE_INFO_FIELD).and_then(|id| from_info(store, id, Some(Vec::new())));
    Comment {
        paragraphs,
        frame,
        ..info.unwrap_or_default()
    }
}

/// The comment on an object (its drawable's field 6) and the comments on ranges of its
/// text (storage field 23), placed at the object's frame (drawable field 1, moved by the
/// enclosing groups' `offset`). `layers` are what the object was drawn as.
pub(crate) fn attached(
    store: &ObjectStore,
    drawable: Option<&Message<'_>>,
    storage: Option<u64>,
    offset: (f64, f64),
    layers: &[Layer],
    out: &mut Vec<Comment>,
) {
    let frame = drawable.and_then(|d| crate::iwa_geometry::frame(&d.message(1)?));
    let frame = frame.map(|f| crate::iwa_geometry::shifted(f, offset));
    let on_object = drawable.and_then(|d| reference(d, DRAWABLE_COMMENT_FIELD));
    if let Some(comment) = on_object.and_then(|id| from_info(store, id, None)) {
        let anchor = CommentAnchor::Object(layers.first().copied());
        out.push(Comment {
            frame,
            anchor,
            ..comment
        });
    }
    let layer = layers.iter().find(|l| matches!(l, Layer::Text(_))).copied();
    for (quote, id) in storage.map(|s| highlights(store, s)).unwrap_or_default() {
        let info = payload(store, id, HIGHLIGHT_TYPE).and_then(|h| reference(&h, HIGHLIGHT_INFO_FIELD));
        if let Some(comment) = info.and_then(|i| from_info(store, i, None)) {
            let anchor = CommentAnchor::Text { layer, quote };
            out.push(Comment {
                frame,
                anchor,
                ..comment
            });
        }
    }
}

/// The highlighted ranges of a storage: (text, highlight id), in order.
fn highlights(store: &ObjectStore, storage: u64) -> Vec<(String, u64)> {
    let Some(storage) = payload(store, storage, STORAGE_TYPE) else {
        return Vec::new();
    };
    let Some(table) = storage.message(STORAGE_HIGHLIGHTS_FIELD) else {
        return Vec::new();
    };
    let units: Vec<u16> = storage
        .string(STORAGE_TEXT_FIELD)
        .unwrap_or_default()
        .encode_utf16()
        .collect();
    let quote = |start: usize, end: usize| {
        let range = units.get(start.min(units.len())..end.clamp(start.min(units.len()), units.len()));
        String::from_utf16_lossy(range.unwrap_or_default())
            .trim()
            .to_owned()
    };
    let mut out = Vec::new();
    let mut open: Option<(usize, u64)> = None;
    for entry in table.repeated_messages(1) {
        let at = entry.varint(1).and_then(|i| usize::try_from(i).ok()).unwrap_or(0);
        if let Some((start, id)) = open.take() {
            out.push((quote(start, at), id));
        }
        open = entry.message(2).and_then(|r| r.varint(1)).map(|id| (at, id));
    }
    if let Some((start, id)) = open {
        out.push((quote(start, units.len()), id));
    }
    out
}

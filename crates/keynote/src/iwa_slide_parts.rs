//! Adding drawables to a slide's content, keeping their drawing order.

use iwork_core::protobuf::Message;

use crate::iwa_shape_turn::Turn;
use crate::{Comment, Layer, Media, Shape, Table, TextBlock};

/// What a slide holds: text blocks, note paragraphs and tables.
#[derive(Default)]
pub(crate) struct SlideContent {
    pub text: Vec<TextBlock>,
    pub notes: Vec<String>,
    pub tables: Vec<Table>,
    pub media: Vec<Media>,
    pub shapes: Vec<crate::Shape>,
    pub comments: Vec<Comment>,
    pub order: Vec<crate::Layer>,
    pub charts: Vec<crate::Chart>,

    /// Each slide drawable (field 7) with the part of `order` it became, for builds.
    pub drawn: Vec<(u64, std::ops::Range<usize>)>,
}

/// Adds `shape` (turned by the enclosing groups, innermost last in `turns`). A shape of size
/// 0 x 0 is auto-sizing text, not a drawn shape, unless it has a fill or a line: those are
/// painted around its text.
pub(crate) fn push_shape(content: &mut SlideContent, turns: &[Turn], shape: Option<Shape>) {
    let painted = |s: &Shape| s.fill.is_some() || s.stroke.is_some();
    let Some(mut shape) = shape.filter(|s| s.frame.width > 0.0 || s.frame.height > 0.0 || painted(s)) else {
        return;
    };
    for turn in turns.iter().rev() {
        shape.path = turn.apply(&shape.path);
    }
    content.order.push(Layer::Shape(content.shapes.len()));
    content.shapes.push(shape);
}

/// Adds a shape, or a placeholder (title, body), which is drawn only when its style paints it.
pub(crate) fn push_painted(content: &mut SlideContent, turns: &[Turn], shape: Option<Shape>, always: bool) {
    let shape = shape.filter(|s| always || s.fill.is_some() || s.stroke.is_some());
    push_shape(content, turns, shape);
}

pub(crate) fn push_media(content: &mut SlideContent, media: Media) {
    content.order.push(Layer::Media(content.media.len()));
    content.media.push(media);
}

pub(crate) fn push_table(content: &mut SlideContent, table: Table) {
    content.order.push(Layer::Table(content.tables.len()));
    content.tables.push(table);
}

pub(crate) fn push_chart(content: &mut SlideContent, chart: crate::Chart) {
    content.order.push(Layer::Chart(content.charts.len()));
    content.charts.push(chart);
}

pub(crate) fn push_text(content: &mut SlideContent, block: TextBlock) {
    content.order.push(Layer::Text(content.text.len()));
    content.text.push(block);
}

pub(crate) fn reference(message: &Message<'_>, field: u32) -> Option<u64> {
    message.message(field)?.varint(1)
}

pub(crate) fn references(message: &Message<'_>, field: u32) -> Vec<u64> {
    message
        .repeated_messages(field)
        .filter_map(|r| r.varint(1))
        .collect()
}

/// A text shape's turn in degrees: shape 1 -> drawable 1 -> geometry 1 -> field 4.
pub(crate) fn rotation(shape: &Message<'_>) -> f64 {
    shape
        .message(1)
        .and_then(|d| d.message(1)?.message(1)?.float(4))
        .map_or(0.0, f64::from)
}

/// Whether master drawable `id` only prompts for content on slides and is not drawn there:
/// a text placeholder, a picture (3005) marked as a media placeholder (field 7 = 3,
/// Keynote's stock photo), or an object the master tags in its field 28 (`tagged`).
pub(crate) fn is_prompt(store: &iwork_core::ObjectStore, id: u64, tagged: &[u64]) -> bool {
    if tagged.contains(&id) {
        return true;
    }
    let Some(object) = store.get(id) else { return false };
    match object.type_id() {
        Some(crate::iwa_slide_text::PLACEHOLDER_TYPE) => true,
        Some(3005) => object.message(0).and_then(|m| m.varint(7)) == Some(3),
        _ => false,
    }
}

/// The objects a master tags as object placeholders: field 28 `{1: tag, 2: object}`.
/// Slides made from the master carry their own copy; the master's is never shown there.
pub(crate) fn tagged(master: &Message<'_>) -> Vec<u64> {
    master
        .repeated_messages(MASTER_TAGS_FIELD)
        .filter_map(|t| reference(&t, 2))
        .collect()
}

const MASTER_TAGS_FIELD: u32 = 28;

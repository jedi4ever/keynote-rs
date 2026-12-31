//! Keynote 6+ text box layout (facts: `docs/format/keynote-iwa.md`, "Text box layout").
//!
//! Shape style (2025) field 11: 1 shrink text to fit, 2 vertical alignment (0 top, 1 middle,
//! 2 bottom), 6 insets `{1..4}` in points; nearest set value wins along the parents (style
//! info 1 -> 1 -> 3).

use iwork_core::protobuf::Message;
use iwork_core::ObjectStore;

use crate::iwa_opacity::SHAPE_STYLE_TYPE;
use crate::{TextLayout, VerticalAlign};

const MAX_PARENTS: usize = 16;

fn styles(store: &ObjectStore, id: Option<u64>) -> Vec<Message<'_>> {
    let mut out = Vec::new();
    let mut next = id;
    while let Some(id) = next.filter(|_| out.len() < MAX_PARENTS) {
        let Some(style) = store
            .get(id)
            .filter(|o| o.type_id() == Some(SHAPE_STYLE_TYPE))
            .and_then(|o| o.message(0))
        else {
            break;
        };
        next = style
            .message(1)
            .and_then(|g| g.message(1))
            .and_then(|i| i.message(3))
            .and_then(|r| r.varint(1));
        out.push(style);
    }
    out
}

/// Vertical alignment and padding of a table cell from cell style properties (6004 field
/// 11, nearest first): 8 vertical alignment (0 top, 1 middle, 2 bottom), 9 padding
/// `{1..4}` in points (left, top, right, bottom like text box insets: inferred, the corpus
/// pads all sides alike).
pub(crate) fn cell_layout(props: &[Message<'_>]) -> (Option<VerticalAlign>, Option<[f64; 4]>) {
    let vertical = props.iter().find_map(|p| p.varint(8)).map(|v| match v {
        1 => VerticalAlign::Middle,
        2 => VerticalAlign::Bottom,
        _ => VerticalAlign::Top,
    });
    let padding = props.iter().find_map(|p| {
        let i = p.message(9)?;
        let side = |f: u32| i.float(f).map_or(0.0, f64::from);
        Some([side(1), side(2), side(3), side(4)])
    });
    (vertical, padding)
}

/// The layout of the text box whose shape style is `id`; `None` without a shape style.
pub(crate) fn layout(store: &ObjectStore, id: Option<u64>) -> Option<TextLayout> {
    let chain = styles(store, id);
    if chain.is_empty() {
        return None;
    }
    let props: Vec<Message<'_>> = chain.iter().filter_map(|s| s.message(11)).collect();
    let varint = |field: u32| props.iter().find_map(|p| p.varint(field));
    let insets = props.iter().find_map(|p| {
        let i = p.message(6)?;
        let side = |f: u32| i.float(f).map_or(0.0, f64::from);
        Some([side(1), side(2), side(3), side(4)])
    });
    Some(TextLayout {
        vertical: match varint(2) {
            Some(1) => VerticalAlign::Middle,
            Some(2) => VerticalAlign::Bottom,
            _ => VerticalAlign::Top,
        },
        shrink_to_fit: varint(1) == Some(1),
        insets,
    })
}

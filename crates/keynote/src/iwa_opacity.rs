//! Keynote 6+ object opacity (facts: `docs/format/keynote-iwa.md`, "Opacity").
//!
//! Shape style (2025): field 1 graphic style, its field 11 properties: 3 opacity. Media style
//! (3016): field 11 properties: 2 opacity. Both inherit through style info field 1 -> 3.

use iwork_core::protobuf::Message;
use iwork_core::ObjectStore;

pub(crate) const SHAPE_STYLE_TYPE: u32 = 2025;
pub(crate) const MEDIA_STYLE_TYPE: u32 = 3016;
const MAX_PARENTS: usize = 16;

/// The opacity of style `id` or its parents, `None` when unset or 1.
pub(crate) fn opacity(store: &ObjectStore, id: Option<u64>) -> Option<f64> {
    let mut next = id;
    for _ in 0..MAX_PARENTS {
        let object = store.get(next?)?;
        let message = object.message(0)?;
        let (style, field) = match object.type_id() {
            Some(SHAPE_STYLE_TYPE) => (message.message(1)?, 3),
            Some(MEDIA_STYLE_TYPE) => (message, 2),
            _ => return None,
        };
        if let Some(value) = style.message(11).and_then(|p| p.float(field)) {
            let value = f64::from(value).clamp(0.0, 1.0);
            return (value < 0.999).then_some(value);
        }
        next = style
            .message(1)
            .and_then(|info| info.message(3))
            .and_then(|r| r.varint(1));
    }
    None
}

/// The style reference of a drawable: shapes (text boxes) at 1 -> 2, pictures and movies at 3.
pub(crate) fn style_ref(message: &Message<'_>, shape: bool) -> Option<u64> {
    if shape {
        message.message(1)?.message(2)?.varint(1)
    } else {
        message.message(3)?.varint(1)
    }
}

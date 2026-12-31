//! Keynote 6+ object facts beside the paint (facts: `docs/format/keynote-iwa.md`, "Object
//! facts"; ADR 0041).
//!
//! Drawable (field 1 of a picture or movie, 1 -> 1 of a shape): 5 locked (0/1), 8 the
//! accessibility description. Reflection: media style (3016) properties 11 -> 4, shape
//! style (2025) graphic properties 1 -> 11 -> 5, `{1: opacity}`; an empty message is no
//! reflection. Nearest set value along the parents (style info 1 -> 3) wins.

use iwork_core::protobuf::Message;
use iwork_core::ObjectStore;

use crate::iwa_opacity::{MEDIA_STYLE_TYPE, SHAPE_STYLE_TYPE};
use crate::{ObjectInfo, Reflection};

const MAX_PARENTS: usize = 16;
const LOCKED_FIELD: u32 = 5;
const DESCRIPTION_FIELD: u32 = 8;
const REFLECTION_OPACITY_FIELD: u32 = 1;

/// The accessibility description and locking of a drawable message.
pub(crate) fn info(drawable: Option<&Message<'_>>) -> ObjectInfo {
    let Some(drawable) = drawable else {
        return ObjectInfo::default();
    };
    ObjectInfo {
        description: drawable
            .string(DESCRIPTION_FIELD)
            .map(str::trim)
            .filter(|d| !d.is_empty())
            .map(str::to_owned),
        locked: drawable.varint(LOCKED_FIELD) == Some(1),
    }
}

/// The reflection of style `id` (shape or media style) or its parents.
pub(crate) fn reflection(store: &ObjectStore, id: Option<u64>) -> Option<Reflection> {
    let mut next = id;
    for _ in 0..MAX_PARENTS {
        let object = store.get(next?)?;
        let message = object.message(0)?;
        let (style, field) = match object.type_id() {
            Some(SHAPE_STYLE_TYPE) => (message.message(1)?, 5),
            Some(MEDIA_STYLE_TYPE) => (message, 4),
            _ => return None,
        };
        if let Some(value) = style.message(11).and_then(|p| p.message(field)) {
            return from_message(&value);
        }
        next = style
            .message(1)
            .and_then(|info| info.message(3))
            .and_then(|r| r.varint(1));
    }
    None
}

/// A stored reflection `{1: opacity}`; `None` when empty or fully transparent.
pub(crate) fn from_message(value: &Message<'_>) -> Option<Reflection> {
    let opacity = f64::from(value.float(REFLECTION_OPACITY_FIELD)?).clamp(0.0, 1.0);
    (opacity > 0.0).then_some(Reflection { opacity })
}

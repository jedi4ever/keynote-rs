//! Keynote 6+ shadows (facts: `docs/format/keynote-iwa.md`, "Shadows").
//!
//! Shape style (2025) graphic style field 11 -> 4, media style (3016) field 11 -> 3: shadow
//! `{1: colour, 2: angle in degrees, 3: offset, 4: blur, 5: opacity, 6: shown (0/1), 7: kind
//! (0 drop, 1 contact, 2 curved)}`. Nearest set value along the parents (1 -> 3) wins.

use iwork_core::protobuf::Message;
use iwork_core::ObjectStore;

use crate::iwa_opacity::{MEDIA_STYLE_TYPE, SHAPE_STYLE_TYPE};
use crate::{Shadow, ShadowKind};

const MAX_PARENTS: usize = 16;

/// The shadow of style `id` or its parents, `None` when unset or hidden.
pub(crate) fn shadow(store: &ObjectStore, id: Option<u64>) -> Option<Shadow> {
    let mut next = id;
    for _ in 0..MAX_PARENTS {
        let object = store.get(next?)?;
        let message = object.message(0)?;
        let (style, field) = match object.type_id() {
            Some(SHAPE_STYLE_TYPE) => (message.message(1)?, 4),
            Some(MEDIA_STYLE_TYPE) => (message, 3),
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

/// A stored shadow message; `None` when hidden (field 6 not 1) or without a colour. Also
/// a text shadow (character property 21, ADR 0038).
pub(crate) fn from_message(value: &Message<'_>) -> Option<Shadow> {
    if value.varint(6) != Some(1) {
        return None;
    }
    let mut color = value.message(1).and_then(|c| crate::iwa_fill::color(&c))?;
    color.alpha *= value.float(5).map_or(1.0, f64::from).clamp(0.0, 1.0);
    let angle = value.float(2).map_or(0.0, f64::from).to_radians();
    let offset = value.float(3).map_or(0.0, f64::from);
    let blur = value
        .varint(4)
        .and_then(|b| u32::try_from(b).ok())
        .map_or(0.0, f64::from);
    let kind = match value.varint(7) {
        Some(1) => ShadowKind::Contact,
        Some(2) => ShadowKind::Curved,
        _ => ShadowKind::Drop,
    };
    Some(Shadow {
        color,
        dx: offset * angle.cos(),
        dy: offset * angle.sin(),
        blur,
        kind,
    })
}

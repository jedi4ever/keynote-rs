//! Objects anchored in a line of text (Keynote 6+): a text storage holds U+FFFC where the
//! object sits, and its attachment table (storage field 9, `{1: UTF-16 index, 2: object}`)
//! points at the object. Facts in `docs/format/keynote-iwa.md`, "Text styles" (ADR 0050).

use iwork_core::ObjectStore;

use crate::iwa_media::{DataMap, IMAGE_TYPE};
use crate::{Frame, Media};

/// A slide-number field.
const SLIDE_NUMBER_TYPE: u32 = 2043;
/// An object inside the line: field 1 references the drawable (a picture, a text shape or a
/// group); fields 2-5 are 0 in every one of 337 downloaded attachments (meaning unknown).
const INLINE_TYPE: u32 = 2003;

/// What sits at an object anchor.
pub(crate) enum Anchor {
    /// The slide-number field (ADR 0041).
    SlideNumber,
    /// A picture inside the line: its frame is at (0, 0) with the stored size.
    Picture(Box<Media>),
    /// Nothing that is read: no attachment, or an inline text shape or group (not drawn yet).
    Unread,
}

/// The object anchored at UTF-16 index `index` through the attachment table `attachments`.
pub(crate) fn anchor(
    store: &ObjectStore,
    data: &DataMap,
    attachments: &[(usize, Option<u64>)],
    index: usize,
) -> Anchor {
    let object = attachments
        .iter()
        .find(|(at, _)| *at == index)
        .and_then(|(_, id)| store.get((*id)?));
    let Some(object) = object else {
        return Anchor::Unread;
    };
    match object.type_id() {
        Some(SLIDE_NUMBER_TYPE) => Anchor::SlideNumber,
        Some(INLINE_TYPE) => {
            let target = object
                .message(0)
                .and_then(|m| m.message(1))
                .and_then(|r| r.varint(1))
                .and_then(|id| store.get(id))
                .filter(|o| o.type_id() == Some(IMAGE_TYPE))
                .and_then(|o| o.message(0));
            target.map_or(Anchor::Unread, |picture| {
                let mut media = crate::iwa_media::image(store, &picture, data, (0.0, 0.0));
                // The stored position is where the picture was last laid out, not its place.
                media.frame = media.frame.map(|f| Frame { x: 0.0, y: 0.0, ..f });
                Anchor::Picture(Box::new(media))
            })
        }
        _ => Anchor::Unread,
    }
}

//! Slides and masters of a Keynote 6+ deck.

use iwork_core::{Limits, ObjectStore};

use crate::deck_parts::DeckParts;
use crate::{iwa_slide_text, iwa_slide_tree, KeynoteError, Master, Slide, SlideRef};

const SLIDE_MASTER_FIELD: u32 = 17;
const SLIDE_NAME_FIELD: u32 = 10;

/// `exists` tells whether the package has an entry (media data is kept only when stored).
pub(crate) fn slides(
    store: &ObjectStore,
    limits: &Limits,
    exists: &dyn Fn(&str) -> bool,
) -> Result<DeckParts, KeynoteError> {
    let data = crate::iwa_media::DataMap::read(store, exists);
    let mut masters = Vec::new();
    for reference in iwa_slide_tree::master_order(store) {
        let id = object_id(reference);
        let content = match id {
            Some(id) => iwa_slide_text::slide_content(store, id, limits, &data, true)?,
            None => iwa_slide_text::SlideContent::default(),
        };
        masters.push(Master {
            reference,
            name: id.and_then(|id| name(store, id)),
            text: content.text,
            media: content.media,
            shapes: content.shapes,
            order: content.order,
        });
    }
    let mut slides = Vec::new();
    let (skipped, thumbnails, depths) = iwa_slide_tree::slide_flags(store);
    for reference in iwa_slide_tree::slide_order(store) {
        let Some(id) = object_id(reference) else {
            continue;
        };
        let content = iwa_slide_text::slide_content(store, id, limits, &data, false)?;
        let message = store.get(id).and_then(|o| o.message(0));
        let master_id = message
            .as_ref()
            .and_then(|s| s.message(SLIDE_MASTER_FIELD)?.varint(1));
        let background = message
            .as_ref()
            .and_then(|s| crate::iwa_fill::background(store, s, &data));
        let master = master_id.and_then(|m| masters.iter().position(|x| x.reference == SlideRef::Object(m)));
        let transition = message.as_ref().and_then(crate::iwa_builds::transition);
        let builds = message.as_ref().map_or_else(Vec::new, |s| {
            crate::iwa_builds::builds(store, s, &content.order, &content.drawn)
        });
        slides.push(Slide {
            reference,
            text: content.text,
            notes: content.notes,
            tables: content.tables,
            media: content.media,
            shapes: content.shapes,
            background,
            comments: content.comments,
            master,
            skipped: skipped.contains(&id),
            depth: depths.get(&id).copied().unwrap_or(0),
            thumbnail: thumbnails.get(&id).and_then(|d| data.by_id(*d)),
            order: content.order,
            charts: content.charts,

            transition,
            builds,
        });
    }
    let slide_size = iwa_slide_tree::slide_size(store);
    Ok(DeckParts {
        slides,
        masters,
        slide_size,
    })
}

fn object_id(reference: SlideRef) -> Option<u64> {
    match reference {
        SlideRef::Object(id) => Some(id),
        SlideRef::XmlElement(_) => None,
    }
}

fn name(store: &ObjectStore, id: u64) -> Option<String> {
    store
        .get(id)?
        .message(0)?
        .string(SLIDE_NAME_FIELD)
        .map(str::to_owned)
}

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
    let masters: Vec<Master> = iwa_slide_tree::master_order(store)
        .into_iter()
        .map(|reference| Master {
            reference,
            name: object_id(reference).and_then(|id| name(store, id)),
        })
        .collect();
    let mut slides = Vec::new();
    for reference in iwa_slide_tree::slide_order(store) {
        let Some(id) = object_id(reference) else {
            continue;
        };
        let content = iwa_slide_text::slide_content(store, id, limits, &data)?;
        let master_id = store
            .get(id)
            .and_then(|o| o.message(0))
            .and_then(|s| s.message(SLIDE_MASTER_FIELD)?.varint(1));
        let master = master_id.and_then(|m| masters.iter().position(|x| x.reference == SlideRef::Object(m)));
        slides.push(Slide {
            reference,
            text: content.text,
            notes: content.notes,
            tables: content.tables,
            media: content.media,
            comments: content.comments,
            master,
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

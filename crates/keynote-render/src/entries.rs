//! The package entries a rendered deck loads.

use std::collections::BTreeSet;

use keynote::{Fill, Presentation};

/// Slide and master pictures, movies and posters, background pictures and slide
/// thumbnails: everything the HTML of [`crate::deck_html`] may load, sorted.
#[must_use]
pub fn used_entries(deck: &Presentation) -> BTreeSet<String> {
    let mut entries = BTreeSet::new();
    let media = deck
        .slides()
        .iter()
        .flat_map(|s| s.media.iter())
        .chain(deck.masters().iter().flat_map(|m| m.media.iter()));
    for item in media {
        entries.extend(item.entry.iter().chain(item.poster.iter()).cloned());
    }
    for slide in deck.slides() {
        if let Some(Fill::Image {
            entry: Some(entry), ..
        }) = &slide.background
        {
            entries.insert(entry.clone());
        }
        entries.extend(slide.thumbnail.iter().cloned());
    }
    entries
}

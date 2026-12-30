//! The package entries a rendered deck loads.

use std::collections::BTreeSet;

use keynote::Presentation;

/// Slide and master pictures, movies and posters, background pictures and slide
/// thumbnails: everything the HTML of [`crate::deck_html`] may load, sorted.
#[must_use]
pub fn used_entries(deck: &Presentation) -> BTreeSet<String> {
    let all: Vec<usize> = (0..deck.slides().len()).collect();
    crate::export::used_entries_for(deck, &all)
}

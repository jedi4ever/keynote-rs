//! What a presentation holds, across its slides: counts, masters, tables and media.

use crate::{Master, Media, Presentation, Slide, Table};

impl Presentation {
    /// The number of slides, skipped ones included (the same as `slides().len()`).
    #[must_use]
    pub fn slide_count(&self) -> usize {
        self.slides().len()
    }

    /// The master `slide` is based on, when known.
    #[must_use]
    pub fn master_of(&self, slide: &Slide) -> Option<&Master> {
        self.masters().get(slide.master?)
    }

    /// Every table with the index (from 0) of the slide it is on, in slide order.
    pub fn tables(&self) -> impl Iterator<Item = (usize, &Table)> {
        self.slides()
            .iter()
            .enumerate()
            .flat_map(|(index, slide)| slide.tables.iter().map(move |t| (index, t)))
    }

    /// Every picture and movie placed on a slide (masters' media left out) with the index
    /// (from 0) of its slide. Read the data with [`Presentation::read_entry`] and
    /// [`Media::entry`].
    pub fn media(&self) -> impl Iterator<Item = (usize, &Media)> {
        self.slides()
            .iter()
            .enumerate()
            .flat_map(|(index, slide)| slide.media.iter().map(move |m| (index, m)))
    }
}

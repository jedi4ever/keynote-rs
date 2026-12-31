//! Slide numbers: a slide-number field in a text box shows the slide's number in the show.
//! Readers put [`SLIDE_NUMBER_MARK`] where the field sits; once the slides are in order,
//! [`number_slides`] writes each slide's number there. ADR 0041.

use crate::deck_parts::DeckParts;
use crate::TextBlock;

/// Stands for a slide-number field in run text until the slides are numbered: a Unicode
/// noncharacter (reserved for a program's internal use, never shown).
pub(crate) const SLIDE_NUMBER_MARK: char = '\u{fdd0}';

/// The number of each slide as Keynote shows it: skipped slides are not numbered and do not
/// count ("Skipped slides aren't numbered", Keynote User Guide, "Show or hide slide
/// numbers").
pub(crate) fn numbers(skipped: impl IntoIterator<Item = bool>) -> Vec<Option<usize>> {
    let mut next = 0;
    skipped
        .into_iter()
        .map(|skipped| {
            (!skipped).then(|| {
                next += 1;
                next
            })
        })
        .collect()
}

/// Replaces every [`SLIDE_NUMBER_MARK`] in the slides' text with the slide's number (nothing
/// on skipped slides and masters).
pub(crate) fn number_slides(parts: &mut DeckParts) {
    let numbers = numbers(parts.slides.iter().map(|s| s.skipped));
    for (slide, number) in parts.slides.iter_mut().zip(numbers) {
        let text = number.map(|n| n.to_string()).unwrap_or_default();
        slide.text.iter_mut().for_each(|b| fill(b, &text));
        let notes = slide.comments.iter_mut().flat_map(|c| c.paragraphs.iter_mut());
        for paragraph in slide.notes.iter_mut().chain(notes) {
            *paragraph = paragraph.replace(SLIDE_NUMBER_MARK, &text);
        }
    }
    for master in &mut parts.masters {
        master.text.iter_mut().for_each(|b| fill(b, ""));
    }
}

fn fill(block: &mut TextBlock, number: &str) {
    let mut changed = false;
    for run in block.styled.iter_mut().flat_map(|p| p.runs.iter_mut()) {
        if run.text.contains(SLIDE_NUMBER_MARK) {
            run.text = run.text.replace(SLIDE_NUMBER_MARK, number);
            changed = true;
        }
    }
    if changed {
        block
            .styled
            .iter_mut()
            .for_each(|p| p.runs.retain(|r| !r.text.is_empty()));
        // Blank paragraphs were dropped on reading; one holding only the field goes too.
        block.styled.retain(|p| !p.text().trim().is_empty());
        block.paragraphs = block.styled.iter().map(crate::Paragraph::text).collect();
    }
}

impl crate::Presentation {
    /// The number Keynote shows on slide `index` (from 1), `None` for a skipped slide or an
    /// index past the end. Skipped slides do not count.
    #[must_use]
    pub fn slide_number(&self, index: usize) -> Option<usize> {
        numbers(self.slides().iter().map(|s| s.skipped))
            .get(index)
            .copied()
            .flatten()
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn skipped_slides_are_not_numbered_and_do_not_count() {
        let numbers = super::numbers([false, true, false, false]);
        assert_eq!(numbers, vec![Some(1), None, Some(2), Some(3)]);
    }
}

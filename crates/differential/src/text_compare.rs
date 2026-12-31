//! Per-slide text verdicts: paragraphs compared as multisets after normalising whitespace.

use keynote::Slide;

use crate::oracle_text::OracleSlide;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Verdict {
    Match,
    /// Everything we read is in libetonyek's text, which has more (e.g. tables).
    Contained,
    Differ,
}

/// Whitespace runs (tabs, line breaks) become one space; object anchors are dropped.
pub(crate) fn normalise(paragraph: &str) -> String {
    let cleaned: String = paragraph.chars().filter(|c| *c != '\u{fffc}').collect();
    cleaned.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn normalised(paragraphs: impl Iterator<Item = String>) -> Vec<String> {
    let mut out: Vec<String> = paragraphs
        .map(|p| normalise(&p))
        .filter(|p| !p.is_empty())
        .collect();
    out.sort();
    out
}

fn compare(ours: &[String], theirs: &[String]) -> Verdict {
    if ours == theirs {
        return Verdict::Match;
    }
    let mut remaining = theirs.to_vec();
    for paragraph in ours {
        match remaining.iter().position(|p| p == paragraph) {
            Some(index) => {
                remaining.remove(index);
            }
            None => return Verdict::Differ,
        }
    }
    Verdict::Contained
}

/// The worst verdict over all slides (text and notes); differing slide counts differ.
/// Also returns the first slide that is not a match, for the report, and the file's pin.
pub(crate) fn compare_deck(ours: &[Slide], theirs: &[OracleSlide]) -> (Verdict, Option<String>, String) {
    if ours.len() != theirs.len() {
        return (
            Verdict::Differ,
            Some(format!("{} slides vs {}", ours.len(), theirs.len())),
            crate::pin::pin(&ours.len(), &theirs.len()),
        );
    }
    let mut worst = Verdict::Match;
    let mut example = None;
    let mut pin = crate::pin::Pin::default();
    for (index, (slide, oracle)) in ours.iter().zip(theirs).enumerate() {
        let our_text = normalised(slide.text.iter().flat_map(|b| b.paragraphs.iter().cloned()));
        let their_text = normalised(oracle.text.iter().cloned());
        let our_notes = normalised(slide.notes.iter().cloned());
        let their_notes = normalised(oracle.notes.iter().cloned());
        pin.add(&(&our_text, &their_text, &our_notes, &their_notes));
        let verdict = compare(&our_text, &their_text).max(compare(&our_notes, &their_notes));
        if verdict > Verdict::Match && example.is_none() {
            let (ours_only, theirs_only) = difference(&our_text, &their_text);
            let (notes_ours, notes_theirs) = difference(&our_notes, &their_notes);
            example = Some(format!(
                "slide {}: only ours {ours_only:?} {notes_ours:?}; only libetonyek {theirs_only:?} {notes_theirs:?}",
                index + 1
            ));
        }
        worst = worst.max(verdict);
    }
    (worst, example, pin.finish())
}

/// Paragraphs only in `ours` and only in `theirs` (multiset difference both ways).
fn difference(ours: &[String], theirs: &[String]) -> (Vec<String>, Vec<String>) {
    let mut theirs_left = theirs.to_vec();
    let mut ours_only = Vec::new();
    for paragraph in ours {
        match theirs_left.iter().position(|p| p == paragraph) {
            Some(index) => {
                theirs_left.remove(index);
            }
            None => ours_only.push(paragraph.clone()),
        }
    }
    (ours_only, theirs_left)
}

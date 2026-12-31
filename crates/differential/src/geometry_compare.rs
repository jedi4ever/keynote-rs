//! Per-file geometry verdicts: slide size, then per slide the multisets of text-object and
//! table frames. *Contained*: every frame libetonyek printed is one of ours (we frame
//! objects it prints otherwise, e.g. text in shapes).

use keynote::{Frame, Presentation};

use crate::oracle_geometry::{round_points, OracleGeometry, Rounded};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Verdict {
    Same,
    Contained,
    Different,
}

fn rounded(frame: &Frame) -> Rounded {
    [
        round_points(frame.x),
        round_points(frame.y),
        round_points(frame.width),
        round_points(frame.height),
    ]
}

/// Off by one in the last printed digit counts as equal (float vs decimal rounding).
fn near(a: &Rounded, b: &Rounded) -> bool {
    a.iter().zip(b).all(|(x, y)| (x - y).abs() <= 1)
}

fn compare(ours: &[Rounded], theirs: &[Rounded]) -> Verdict {
    let mut left: Vec<Rounded> = ours.to_vec();
    for frame in theirs {
        match left.iter().position(|o| near(o, frame)) {
            Some(index) => {
                left.remove(index);
            }
            None => return Verdict::Different,
        }
    }
    if left.is_empty() {
        Verdict::Same
    } else {
        Verdict::Contained
    }
}

pub(crate) fn compare_deck(deck: &Presentation, theirs: &OracleGeometry) -> (Verdict, Option<String>) {
    let slides = deck.slides();
    if slides.len() != theirs.sizes.len() {
        return (Verdict::Different, Some("slide count differs".into()));
    }
    let size = deck
        .slide_size()
        .map(|s| [round_points(s.width), round_points(s.height), 0, 0]);
    if let Some(wrong) = theirs.sizes.iter().find(|s| Some(**s) != size) {
        return (
            Verdict::Different,
            Some(format!("slide size: ours {size:?}, libetonyek {wrong:?}")),
        );
    }
    let mut worst = (Verdict::Same, None);
    for (index, slide) in slides.iter().enumerate() {
        let text: Vec<Rounded> = slide
            .text
            .iter()
            .filter_map(|b| b.frame.as_ref())
            .map(rounded)
            .collect();
        // libetonyek prints no Keynote 1 tables (plug-in data): compare the text frames it
        // prints (ADR 0030).
        let keynote_1 = deck.generation() == keynote::Generation::Apxl1;
        let tables: Vec<Rounded> = slide
            .tables
            .iter()
            .filter(|_| !keynote_1)
            .filter_map(|t| t.frame.as_ref())
            .map(rounded)
            .collect();
        let verdict = compare(&text, &theirs.text[index]).max(compare(&tables, &theirs.tables[index]));
        if verdict > worst.0 {
            let example = format!(
                "slide {}: text ours {text:?} libetonyek {:?}; tables ours {tables:?} libetonyek {:?}",
                index + 1,
                theirs.text[index],
                theirs.tables[index]
            );
            worst = (verdict, Some(example));
        }
    }
    worst
}

//! Per-file style verdicts: per slide, the multiset of `(style, run text)` and of
//! `(alignment, paragraph text)`, after merging adjacent runs of one style and normalising
//! whitespace. Absent bold/italic counts as not bold/italic (libetonyek prints only `bold`
//! and `italic`); natural alignment counts as absent.

use keynote::{Alignment, Color, Slide};

use crate::oracle_geometry::round_points;
use crate::oracle_styles::{link_marker, StyleKey, StyledParagraph};
use crate::text_compare::normalise;

pub(crate) fn hex(color: &Color) -> String {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    // libetonyek prints each channel as `v * 256 - 0.5` truncated (0.5124 -> 0x82, 0.99999 -> 0xff).
    let byte = |v: f64| (v.clamp(0.0, 1.0) * 256.0 - 0.5).clamp(0.0, 255.0) as u8;
    format!(
        "#{:02x}{:02x}{:02x}",
        byte(color.red),
        byte(color.green),
        byte(color.blue)
    )
}

fn alignment_name(alignment: Option<Alignment>) -> Option<String> {
    let name = match alignment? {
        Alignment::Left => "left",
        Alignment::Right => "right",
        Alignment::Center => "center",
        Alignment::Justified => "justify",
        Alignment::Natural => return None,
    };
    Some(name.to_owned())
}

fn ours(slide: &Slide) -> Vec<StyledParagraph> {
    let paragraphs = slide.text.iter().flat_map(|b| b.styled.iter());
    paragraphs
        .map(|p| StyledParagraph {
            alignment: alignment_name(p.alignment),
            runs: p
                .runs
                .iter()
                .map(|r| {
                    let s = &r.style;
                    let key: StyleKey = (
                        s.font.clone(),
                        s.size.map(round_points),
                        s.bold == Some(true),
                        s.italic == Some(true),
                        s.color.as_ref().map(hex),
                    );
                    // libetonyek prints link text without a span: compare it as a marker.
                    (if r.link.is_some() { link_marker() } else { key }, r.text.clone())
                })
                .collect(),
        })
        .collect()
}

/// Paragraph text for the alignment check: whitespace removed (libetonyek drops
/// indentation whitespace between spans).
fn bare(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

type Keys = (Vec<(StyleKey, String)>, Vec<(Option<String>, String)>);

/// Both sides' keys; runs whose text libetonyek printed without a style are left out.
fn keys(paragraphs: &[StyledParagraph]) -> Keys {
    let mut runs: Vec<(StyleKey, String)> = Vec::new();
    let mut aligned = Vec::new();
    for paragraph in paragraphs {
        let mut merged: Vec<(StyleKey, String)> = Vec::new();
        for (style, text) in &paragraph.runs {
            match merged.last_mut() {
                Some((last, so_far)) if last == style => so_far.push_str(text),
                _ => merged.push((style.clone(), text.clone())),
            }
        }
        let text: String = paragraph.runs.iter().map(|r| r.1.as_str()).collect();
        if normalise(&text).is_empty() {
            continue;
        }
        let bare_text = bare(&text);
        if !bare_text.is_empty() {
            aligned.push((paragraph.alignment.clone(), bare_text));
        }
        let kept = merged.into_iter().filter(|(s, _)| *s != link_marker());
        runs.extend(
            kept.map(|(s, t)| (s, normalise(&t)))
                .filter(|(_, t)| !t.is_empty()),
        );
    }
    runs.sort();
    aligned.sort();
    (runs, aligned)
}

/// `(matches, example)`.
pub(crate) fn compare_deck(slides: &[Slide], theirs: &[Vec<StyledParagraph>]) -> (bool, Option<String>) {
    if slides.len() != theirs.len() {
        return (false, Some("slide count differs".into()));
    }
    for (index, (slide, oracle)) in slides.iter().zip(theirs).enumerate() {
        let (our_runs, our_aligned) = keys(&ours(slide));
        let (their_runs, their_aligned) = keys(oracle);
        if our_runs != their_runs || our_aligned != their_aligned {
            let first = |a: &[(StyleKey, String)], b: &[(StyleKey, String)]| {
                a.iter().find(|x| !b.contains(x)).cloned()
            };
            let example = format!(
                "slide {}: ours {:?} libetonyek {:?}; alignment ours {:?} libetonyek {:?}",
                index + 1,
                first(&our_runs, &their_runs),
                first(&their_runs, &our_runs),
                our_aligned.iter().find(|x| !their_aligned.contains(x)),
                their_aligned.iter().find(|x| !our_aligned.contains(x)),
            );
            return (false, Some(example));
        }
    }
    (true, None)
}

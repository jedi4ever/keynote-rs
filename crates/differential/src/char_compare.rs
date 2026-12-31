//! Per-file character effect verdicts (ADR 0038): per slide, the multiset of `(effects,
//! run text)` for runs with at least one effect, after merging adjacent runs with the same
//! effects and normalising whitespace. Link text is left out (libetonyek prints it
//! without a span).

use keynote::{Capitals, CharStyle, Script, Slide, TextLine};

use crate::oracle_char_effects::{EffectKey, EffectParagraph, KEYS};
use crate::text_compare::normalise;

fn line(line: Option<TextLine>) -> Option<String> {
    match line? {
        TextLine::Single => Some("single".into()),
        TextLine::Double => Some("double".into()),
        TextLine::None => None,
    }
}

/// libetonyek's value of each compared attribute for our run style, in [`KEYS`] order.
pub(crate) fn key(style: &CharStyle) -> EffectKey {
    let e = &style.effects;
    let position = match (e.script, e.baseline_shift.filter(|v| v.abs() > 1e-9)) {
        (Some(Script::Superscript), _) => Some("super".to_owned()),
        (Some(Script::Subscript), _) => Some("sub".to_owned()),
        (_, Some(shift)) => style
            .size
            .map(|size| format!("{:.2}% 100%", shift / size * 100.0)),
        _ => None,
    };
    let transform = match e.capitals {
        Some(Capitals::AllCaps) => Some("uppercase".to_owned()),
        Some(Capitals::TitleCaps) => Some("capitalize".to_owned()),
        _ => None,
    };
    let shadow = e.shadow.as_ref().map(|s| {
        // libetonyek's unit: 1/60 point (one sample, dir 8 `group_complex.key`: 5 pt at 315
        // degrees printed as `212* -212*`).
        let hex = crate::style_compare::hex(&s.color);
        format!("{hex} {:.0}* {:.0}*", s.dx * 60.0, s.dy * 60.0)
    });
    let values = [
        e.tracking.map(|t| format!("{:.4}%", (1.0 + t) * 100.0)),
        line(e.underline),
        line(e.strikethrough),
        e.outline.filter(|o| *o).map(|_| "true".to_owned()),
        shadow,
        position,
        transform,
        (e.capitals == Some(Capitals::SmallCaps)).then(|| "small-caps".to_owned()),
        e.highlight.as_ref().map(crate::style_compare::hex),
        e.language
            .as_ref()
            .map(|l| l.split(['_', '-']).next().unwrap_or("").to_owned()),
    ];
    let pairs = KEYS
        .iter()
        .zip(values)
        .filter_map(|(k, v)| Some(format!("{k}={}", v?)));
    pairs.collect::<Vec<_>>().join("; ")
}

fn ours(slide: &Slide) -> Vec<EffectParagraph> {
    let paragraphs = slide.text.iter().flat_map(|b| b.styled.iter());
    let runs = |p: &keynote::Paragraph| -> EffectParagraph {
        let run = |r: &keynote::Run| (r.link.is_none().then(|| key(&r.style)), r.text.clone());
        p.runs.iter().map(run).collect()
    };
    paragraphs.map(runs).collect()
}

/// The sorted `(effects, text)` pairs of runs with effects.
fn keys(paragraphs: &[EffectParagraph]) -> Vec<(EffectKey, String)> {
    let mut out = Vec::new();
    for paragraph in paragraphs {
        let mut merged: Vec<(Option<EffectKey>, String)> = Vec::new();
        for (key, text) in paragraph {
            match merged.last_mut() {
                Some((last, so_far)) if last == key => so_far.push_str(text),
                _ => merged.push((key.clone(), text.clone())),
            }
        }
        let kept = merged
            .into_iter()
            .filter_map(|(k, t)| Some((k.filter(|k| !k.is_empty())?, normalise(&t))));
        out.extend(kept.filter(|(_, t)| !t.is_empty()));
    }
    out.sort();
    out
}

/// `(matches, example, pin)` for one file.
pub(crate) fn compare_deck(
    slides: &[Slide],
    theirs: &[Vec<EffectParagraph>],
) -> (bool, Option<String>, String) {
    let ours: Vec<_> = slides.iter().map(|s| keys(&ours(s))).collect();
    let theirs: Vec<_> = theirs.iter().map(|s| keys(s)).collect();
    let pin = crate::pin::pin(&ours, &theirs);
    if ours.len() != theirs.len() {
        return (false, Some("slide count differs".into()), pin);
    }
    for (index, (a, b)) in ours.iter().zip(&theirs).enumerate() {
        if a != b {
            let first = |x: &[(EffectKey, String)], y: &[(EffectKey, String)]| {
                x.iter().find(|v| !y.contains(v)).cloned()
            };
            let example = format!(
                "slide {}: ours {:?} libetonyek {:?}",
                index + 1,
                first(a, b),
                first(b, a)
            );
            return (false, Some(example), pin);
        }
    }
    (true, None, pin)
}

#[cfg(test)]
#[path = "char_compare_tests.rs"]
mod tests;

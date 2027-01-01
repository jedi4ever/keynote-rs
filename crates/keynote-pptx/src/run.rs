//! Runs: font, size, colour, face and the character effects DrawingML has.

use keynote::{Capitals, Script, TextLine};
use pptx_writer::{Caps, Color, Run, Strike, Underline};

use crate::context::Context;
use crate::font::face;
use crate::units::color;
use crate::Loss;

/// DrawingML's usual raise and drop for superscript and subscript (PowerPoint draws them
/// smaller by itself).
const SUPERSCRIPT: f64 = 0.3;
const SUBSCRIPT: f64 = -0.25;

/// A run at `default_size` points when its style stores none; `fade` is the text box's
/// opacity.
pub(crate) fn run(r: &keynote::Run, default_size: f64, fade: f64, cx: &mut Context) -> Run {
    if r.picture.is_some() {
        // Level 1 writes no pictures inside text: counted, the run stays empty.
        cx.left_out.add(Loss::InlinePicture, 1);
    }
    let style = &r.style;
    let size = style.size.filter(|s| *s > 0.0).unwrap_or(default_size);
    let effects = &style.effects;
    let mut out = Run::new(titled(&r.text, effects.capitals)).size(size);
    if let Some(name) = &style.font {
        let f = face(name);
        out = out.font(f.family).bold(f.bold).italic(f.italic);
    }
    if let Some(bold) = style.bold {
        out.bold = out.bold || bold;
    }
    if let Some(italic) = style.italic {
        out.italic = out.italic || italic;
    }
    let text = style.color.as_ref().map_or(Color::rgb(0, 0, 0), color);
    out = out.color(text.with_alpha(text.alpha * fade));
    out.underline = match effects.underline {
        Some(TextLine::Single) => Underline::Single,
        Some(TextLine::Double) => Underline::Double,
        _ => Underline::None,
    };
    out.strike = match effects.strikethrough {
        Some(TextLine::Single) => Strike::Single,
        Some(TextLine::Double) => Strike::Double,
        _ => Strike::None,
    };
    out.caps = match effects.capitals {
        Some(Capitals::AllCaps) => Caps::All,
        Some(Capitals::SmallCaps) => Caps::Small,
        _ => Caps::None,
    };
    if let Some(tracking) = effects.tracking.filter(|t| t.is_finite() && *t != 0.0) {
        out.letter_spacing = Some(tracking * size);
    }
    out.baseline = match (effects.script, effects.baseline_shift) {
        (Some(Script::Superscript), _) => Some(SUPERSCRIPT),
        (Some(Script::Subscript), _) => Some(SUBSCRIPT),
        (_, Some(shift)) if shift.is_finite() && shift != 0.0 => Some(shift / size),
        _ => None,
    };
    out.highlight = effects.highlight.as_ref().map(color);
    out.lang = effects.language.as_ref().map(|l| l.replace('_', "-"));
    out.link.clone_from(&r.link);
    if effects.outline == Some(true) {
        cx.left_out.add(Loss::OutlinedText, 1);
    }
    if effects.shadow.is_some() {
        cx.left_out.add(Loss::TextShadow, 1);
    }
    out
}

/// DrawingML has all capitals and small capitals but no title case: the text itself is
/// changed (the first letter of each word a capital).
fn titled(text: &str, capitals: Option<Capitals>) -> String {
    if capitals != Some(Capitals::TitleCaps) {
        return text.to_owned();
    }
    let mut start = true;
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if start {
            out.extend(c.to_uppercase());
        } else {
            out.push(c);
        }
        start = c.is_whitespace();
    }
    out
}

#[cfg(test)]
#[path = "run_tests.rs"]
mod tests;

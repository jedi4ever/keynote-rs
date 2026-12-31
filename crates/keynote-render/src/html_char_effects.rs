//! Character effects on the page (ADR 0038): letter spacing, lines, outline, shadow,
//! baseline, capitals, highlight as CSS of the run's `<span>`, the language as `lang`.

use std::fmt::Write as _;

use keynote::{Capitals, CharStyle, Script, TextLine};

use crate::css_color::declarations;

/// Superscript and subscript text size relative to the run's (inferred, not measured).
const SCRIPT_SCALE: f64 = 2.0 / 3.0;

/// The CSS of the run's effects, appended after its font, size and colour.
pub(crate) fn effects_css(style: &CharStyle) -> String {
    let effects = &style.effects;
    let mut css = String::new();
    if let Some(tracking) = effects.tracking.filter(|t| t.abs() > 1e-6) {
        let _ = write!(css, "letter-spacing:{tracking:.4}em;");
    }
    let mut lines = Vec::new();
    let mut double = false;
    for (line, name) in [
        (effects.underline, "underline"),
        (effects.strikethrough, "line-through"),
    ] {
        if matches!(line, Some(TextLine::Single | TextLine::Double)) {
            lines.push(name);
            double |= line == Some(TextLine::Double);
        }
    }
    if !lines.is_empty() {
        let _ = write!(css, "text-decoration-line:{};", lines.join(" "));
        if double {
            css.push_str("text-decoration-style:double;");
        }
    }
    if effects.outline == Some(true) {
        // Hollow letters: the outline in the text colour, nothing inside.
        css.push_str("-webkit-text-stroke:0.03em currentColor;-webkit-text-fill-color:transparent;");
    }
    if let Some(s) = effects.shadow.as_ref().filter(|s| s.color.alpha > 0.0) {
        let shadow = |paint: &dyn Fn(&keynote::Color) -> String| {
            format!(
                "calc(var(--k,1)*{:.2}px) calc(var(--k,1)*{:.2}px) calc(var(--k,1)*{:.2}px) {}",
                s.dx,
                s.dy,
                s.blur,
                paint(&s.color)
            )
        };
        css.push_str(&declarations("text-shadow", &[&s.color], &shadow));
    }
    let shift = effects.baseline_shift.filter(|v| v.abs() > 1e-6);
    match (effects.script, shift) {
        (Some(script @ (Script::Superscript | Script::Subscript)), _) => {
            let side = if script == Script::Superscript {
                "super"
            } else {
                "sub"
            };
            let _ = write!(css, "vertical-align:{side};");
            if let Some(size) = style.size {
                let _ = write!(css, "font-size:calc(var(--k,1)*{:.2}px);", size * SCRIPT_SCALE);
            }
        }
        (_, Some(shift)) => {
            let _ = write!(css, "vertical-align:calc(var(--k,1)*{shift:.2}px);");
        }
        _ => {}
    }
    match effects.capitals {
        Some(Capitals::AllCaps) => css.push_str("text-transform:uppercase;"),
        Some(Capitals::TitleCaps) => css.push_str("text-transform:capitalize;"),
        Some(Capitals::SmallCaps) => css.push_str("font-variant-caps:small-caps;"),
        _ => {}
    }
    if let Some(c) = effects.highlight.filter(|c| c.alpha > 0.0) {
        css.push_str(&declarations("background-color", &[&c], &|paint| paint(&c)));
    }
    match effects.ligatures {
        Some(keynote::Ligatures::None) => css.push_str("font-variant-ligatures:none;"),
        Some(keynote::Ligatures::All) => {
            css.push_str("font-variant-ligatures:common-ligatures discretionary-ligatures;");
        }
        _ => {}
    }
    css
}

/// ` lang="..."` for a run with a stored language (`en_US` becomes `en-US`), else nothing.
pub(crate) fn lang_attribute(style: &CharStyle) -> String {
    let Some(tag) = style.effects.language.as_deref() else {
        return String::new();
    };
    let tag: String = tag
        .chars()
        .map(|c| if c == '_' { '-' } else { c })
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
        .collect();
    if tag.is_empty() {
        String::new()
    } else {
        format!(" lang=\"{tag}\"")
    }
}

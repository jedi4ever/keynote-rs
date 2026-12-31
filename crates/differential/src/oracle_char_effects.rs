//! Character effects libetonyek printed on slides (`openSpan` attributes): letter spacing,
//! underline, strike-through, outline, shadow, text position, capitals, highlight and
//! language; outside masters, notes, comments and tables (ADR 0038).

use std::path::Path;

use crate::oracle_styles::attribute;

/// The compared `openSpan` attributes, in this order.
pub(crate) const KEYS: [&str; 10] = [
    "fo:letter-spacing",
    "style:text-underline-type",
    "style:text-line-through-type",
    "style:text-outline",
    "fo:text-shadow",
    "style:text-position",
    "fo:text-transform",
    "fo:font-variant",
    "fo:background-color",
    "fo:language",
];

/// A run's effects as `name=value` pairs joined by `; ` (empty: no effect).
pub(crate) type EffectKey = String;

/// One paragraph's runs `(effects, text)`; link text (printed without a span) is `None`.
pub(crate) type EffectParagraph = Vec<(Option<EffectKey>, String)>;

fn span_key(call: &str) -> EffectKey {
    let pairs = KEYS
        .iter()
        .filter_map(|key| Some(format!("{key}={}", attribute(call, key)?)));
    pairs.collect::<Vec<_>>().join("; ")
}

/// Paragraphs per slide; `None` without a trace.
pub(crate) fn oracle_effects(path: &Path) -> Option<Vec<Vec<EffectParagraph>>> {
    let mut raw = path.as_os_str().to_owned();
    raw.push(".raw");
    let trace = std::fs::read_to_string(raw).ok()?;
    let mut slides: Vec<Vec<EffectParagraph>> = Vec::new();
    let (mut skip, mut in_slide) = (0usize, false);
    let mut span: Option<EffectKey> = None;
    for line in trace.lines() {
        let call = line.trim_start();
        let call = call.strip_prefix("RawPainter::").unwrap_or(call);
        let name = call.split(['(', ' ']).next().unwrap_or("");
        match name {
            "startSlide" => {
                slides.push(Vec::new());
                in_slide = true;
            }
            "endSlide" => in_slide = false,
            "startNotes" | "startComment" | "startTableObject" | "startMasterSlide" => skip += 1,
            "endNotes" | "endComment" | "endTableObject" | "endMasterSlide" => skip = skip.saturating_sub(1),
            _ if skip > 0 || !in_slide => {}
            "openParagraph" | "openListElement" => slides.last_mut()?.push(Vec::new()),
            "openSpan" => span = Some(span_key(call)),
            "closeSpan" => span = None,
            "insertText" | "insertSpace" | "insertTab" | "insertLineBreak" => {
                let text = match name {
                    "insertText" => call
                        .strip_prefix("insertText(")
                        .and_then(|t| t.strip_suffix(')'))
                        .unwrap_or(""),
                    _ => " ",
                };
                if let Some(paragraph) = slides.last_mut().and_then(|s| s.last_mut()) {
                    paragraph.push((span.clone(), text.to_owned()));
                }
            }
            _ => {}
        }
    }
    Some(slides)
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_span_key_lists_the_effects_in_a_fixed_order() {
        let call = "openSpan(fo:color: #000000, fo:language: en, fo:letter-spacing: 99.0000%, \
                    style:font-name: X, style:text-underline-type: single)";
        assert_eq!(
            super::span_key(call),
            "fo:letter-spacing=99.0000%; style:text-underline-type=single; fo:language=en"
        );
        assert_eq!(super::span_key("openSpan(fo:color: #000000)"), "");
    }
}

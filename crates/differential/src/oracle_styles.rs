//! Styled runs libetonyek printed on slides (`openSpan` attributes, `openParagraph`
//! alignment), outside masters, notes, comments and tables.

use std::path::Path;

/// `(font, size in 1/10000 inch, bold, italic, colour "#rrggbb")`.
pub(crate) type StyleKey = (Option<String>, Option<i64>, bool, bool, Option<String>);

/// One paragraph: alignment and runs `(style, text)`.
#[derive(Default, Clone)]
pub(crate) struct StyledParagraph {
    pub alignment: Option<String>,
    pub runs: Vec<(StyleKey, String)>,
}

pub(crate) fn attribute<'a>(call: &'a str, key: &str) -> Option<&'a str> {
    let at = call.find(&format!("{key}: "))? + key.len() + 2;
    let rest = &call[at..];
    let end = rest
        .find(", ")
        .unwrap_or_else(|| rest.rfind(')').unwrap_or(rest.len()));
    Some(&rest[..end])
}

fn span_style(call: &str) -> StyleKey {
    #[allow(clippy::cast_possible_truncation)]
    let size = attribute(call, "fo:font-size")
        .and_then(|s| s.strip_suffix("in")?.parse::<f64>().ok())
        .map(|v| (v * 10_000.0).round() as i64);
    (
        attribute(call, "style:font-name").map(str::to_owned),
        size,
        attribute(call, "fo:font-weight") == Some("bold"),
        attribute(call, "fo:font-style") == Some("italic"),
        attribute(call, "fo:color").map(str::to_owned),
    )
}

/// Paragraphs per slide; `None` without a trace.
pub(crate) fn oracle_styles(path: &Path) -> Option<Vec<Vec<StyledParagraph>>> {
    let mut raw = path.as_os_str().to_owned();
    raw.push(".raw");
    let trace = std::fs::read_to_string(raw).ok()?;
    let mut slides: Vec<Vec<StyledParagraph>> = Vec::new();
    let (mut skip, mut in_slide) = (0usize, false);
    let mut span: Option<StyleKey> = None;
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
            "openParagraph" | "openListElement" => {
                let alignment = attribute(call, "fo:text-align").map(str::to_owned);
                slides.last_mut()?.push(StyledParagraph {
                    alignment,
                    ..StyledParagraph::default()
                });
            }
            "openSpan" => span = Some(span_style(call)),
            "closeSpan" => span = None,
            "insertText" | "insertSpace" | "insertTab" | "insertLineBreak" => {
                let text = match name {
                    "insertText" => call
                        .strip_prefix("insertText(")
                        .and_then(|t| t.strip_suffix(')'))
                        .unwrap_or(""),
                    _ => " ",
                };
                let Some(paragraph) = slides.last_mut().and_then(|s| s.last_mut()) else {
                    continue;
                };
                match span.clone() {
                    Some(style) => paragraph.runs.push((style, text.to_owned())),
                    None => {
                        // A marker run so adjacent runs do not merge across the link.
                        paragraph.runs.push((link_marker(), text.to_owned()));
                    }
                }
            }
            _ => {}
        }
    }
    Some(slides)
}

/// The style of the empty marker run standing for unstyled (link) text.
pub(crate) fn link_marker() -> StyleKey {
    (Some("\u{0}link".to_owned()), None, false, false, None)
}

//! Paragraph properties libetonyek printed on slides (`openParagraph` / `openListElement`
//! attributes) with each paragraph's text, outside masters, notes, comments and tables
//! (ADR 0039). Tabs, line breaks and extra spaces are kept as `\t`, U+2028 and ` `.

use std::collections::BTreeMap;
use std::path::Path;

use crate::oracle_styles::attribute;

/// One paragraph: attribute name -> printed value, and its text.
#[derive(Debug, Default, Clone)]
pub(crate) struct OracleParagraph {
    pub props: BTreeMap<String, String>,
    pub text: String,
}

/// Paragraph attributes compared by ADR 0039.
const KEYS: [&str; 6] = [
    "fo:margin-left",
    "fo:margin-right",
    "fo:text-indent",
    "fo:margin-top",
    "fo:margin-bottom",
    "fo:line-height",
];

/// The `librevenge:tab-stops` list as `position type` items, e.g. `1.0000in left`.
pub(crate) fn tab_stops(call: &str) -> Vec<String> {
    const KEY: &str = "librevenge:tab-stops: (";
    let Some(at) = call.find(KEY) else {
        return Vec::new();
    };
    let rest = &call[at + KEY.len()..];
    let mut out = Vec::new();
    for item in rest.split("(style:").skip(1) {
        let item = format!("style:{}", item.split(')').next().unwrap_or(""));
        let position = attribute(&item, "style:position").unwrap_or("");
        let kind = attribute(&item, "style:type").unwrap_or("");
        out.push(format!("{position} {kind}"));
    }
    out
}

fn properties(call: &str) -> BTreeMap<String, String> {
    let mut props: BTreeMap<String, String> = KEYS
        .iter()
        .filter_map(|k| Some(((*k).to_owned(), attribute(call, k)?.to_owned())))
        .collect();
    let stops = tab_stops(call);
    if !stops.is_empty() {
        props.insert("librevenge:tab-stops".to_owned(), stops.join(", "));
    }
    props
}

fn last(slides: &mut [Vec<OracleParagraph>]) -> Option<&mut OracleParagraph> {
    slides.last_mut()?.last_mut()
}

/// Paragraphs per slide; `None` without a trace.
pub(crate) fn oracle_paragraphs(path: &Path) -> Option<Vec<Vec<OracleParagraph>>> {
    let mut raw = path.as_os_str().to_owned();
    raw.push(".raw");
    let trace = std::fs::read_to_string(raw).ok()?;
    let mut slides: Vec<Vec<OracleParagraph>> = Vec::new();
    let (mut skip, mut in_slide) = (0usize, false);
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
            "openParagraph" | "openListElement" => slides.last_mut()?.push(OracleParagraph {
                props: properties(call),
                text: String::new(),
            }),
            "insertText" => {
                let text = call.strip_prefix("insertText(").and_then(|t| t.strip_suffix(')'));
                if let (Some(p), Some(text)) = (last(&mut slides), text) {
                    p.text.push_str(text);
                }
            }
            "insertTab" | "insertSpace" | "insertLineBreak" => {
                if let Some(p) = last(&mut slides) {
                    p.text.push(match name {
                        "insertTab" => '\t',
                        "insertSpace" => ' ',
                        _ => '\u{2028}',
                    });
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
    fn tab_stops_are_read_as_position_and_type() {
        let call = "openParagraph(fo:widows: 2, librevenge:tab-stops: ((style:position: 0.1528in, \
style:type: left), (style:position: 0.5000in, style:type: left)))";
        assert_eq!(super::tab_stops(call), vec!["0.1528in left", "0.5000in left"]);
        let props = super::properties("openParagraph(fo:margin-left: 0.2719in, fo:orphans: 2)");
        assert_eq!(props.get("fo:margin-left").map(String::as_str), Some("0.2719in"));
    }
}

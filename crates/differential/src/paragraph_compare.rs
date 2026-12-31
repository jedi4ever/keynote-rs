//! Paragraph layout vs libetonyek (ADR 0039): per slide the multiset of (value, paragraph
//! text without whitespace) for indents, paragraph spacing, line height, tab stops, and the
//! tabs, line breaks and extra spaces inside the text. Values are printed the way libetonyek
//! prints them (inches with four decimals, line height in percent); an absent value counts
//! as zero (100 % line height, no tab stops).

use keynote::{LineSpacingMode, Paragraph, Slide};

use crate::oracle_paragraphs::OracleParagraph;

/// The facts this module compares, as report names.
pub(crate) const FACTS: [&str; 5] = [
    "indents",
    "paragraph-spacing",
    "line-height",
    "tab-stops",
    "breaks",
];

fn inches(points: Option<f64>) -> String {
    format!("{:.4}in", points.unwrap_or(0.0) / 72.0 + 0.0)
}

/// `0.0000in` for an absent or zero length, so both sides read alike.
fn length(value: Option<&String>) -> String {
    value.map_or_else(|| inches(None), |v| v.replace("-0.0000in", "0.0000in"))
}

fn percent(value: Option<&str>) -> Option<String> {
    value.filter(|v| *v != "100.0000%").map(str::to_owned)
}

/// The tabs (`T`), line breaks (U+2028, `L`) and runs of two or more spaces (`S`) of `text`.
/// A run of spaces holding a line feed is the indentation of a hand-formatted Keynote 2-5
/// file (a line feed is no line break there): it is left out.
fn breaks(text: &str) -> String {
    let mut out = String::new();
    let (mut spaces, mut feed) = (0, false);
    for c in text.chars().chain(std::iter::once('x')) {
        if c == ' ' || c == '\n' {
            spaces += 1;
            feed |= c == '\n';
            continue;
        }
        if spaces >= 2 && !feed {
            out.push('S');
        }
        (spaces, feed) = (0, false);
        match c {
            '\t' => out.push('T'),
            '\u{2028}' => out.push('L'),
            _ => {}
        }
    }
    out
}

fn ours_value(fact: &str, p: &Paragraph) -> String {
    match fact {
        "indents" => format!(
            "left {}, first {}, right {}",
            inches(p.left_indent),
            inches(p.first_line_indent),
            inches(p.right_indent)
        ),
        "paragraph-spacing" => format!(
            "before {}, after {}",
            inches(p.space_before),
            inches(p.space_after)
        ),
        "line-height" => {
            let relative = p
                .line_spacing
                .filter(|_| p.line_spacing_mode == LineSpacingMode::Relative);
            let printed = relative.map(|v| format!("{:.4}%", v * 100.0));
            percent(printed.as_deref()).unwrap_or_default()
        }
        "tab-stops" => {
            let stops = p.tab_stops.iter().map(|s| {
                // libetonyek prints a decimal stop as a `char` stop on `.`.
                let kind = match s.alignment {
                    keynote::TabAlignment::Decimal => "char".to_owned(),
                    other => format!("{other:?}").to_lowercase(),
                };
                format!("{} {kind}", inches(Some(s.position)))
            });
            stops.collect::<Vec<_>>().join(", ")
        }
        _ => breaks(&p.text()),
    }
}

fn theirs_value(fact: &str, p: &OracleParagraph) -> String {
    let get = |key: &str| p.props.get(key);
    match fact {
        "indents" => format!(
            "left {}, first {}, right {}",
            length(get("fo:margin-left")),
            length(get("fo:text-indent")),
            length(get("fo:margin-right"))
        ),
        "paragraph-spacing" => format!(
            "before {}, after {}",
            length(get("fo:margin-top")),
            length(get("fo:margin-bottom"))
        ),
        "line-height" => percent(get("fo:line-height").map(String::as_str)).unwrap_or_default(),
        "tab-stops" => get("librevenge:tab-stops").cloned().unwrap_or_default(),
        _ => breaks(&p.text),
    }
}

fn bare(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_whitespace() && *c != '\u{fffc}')
        .collect()
}

type Keys = Vec<(String, String)>;

fn sorted(mut keys: Keys) -> Keys {
    keys.retain(|(_, text)| !text.is_empty());
    keys.sort();
    keys
}

/// Per slide our keys and libetonyek's for `fact`.
fn slide_keys(fact: &str, slide: &Slide, theirs: &[OracleParagraph]) -> (Keys, Keys) {
    let ours = slide.text.iter().flat_map(|b| b.styled.iter());
    let ours = ours.map(|p| (ours_value(fact, p), bare(&p.text()))).collect();
    let theirs = theirs
        .iter()
        .map(|p| (theirs_value(fact, p), bare(&p.text)))
        .collect();
    (sorted(ours), sorted(theirs))
}

/// `(same, example, pin)` for one fact; `None` when the fact has nothing to compare in the
/// file (tab stops and breaks: neither side has any).
pub(crate) fn compare_deck(
    fact: &str,
    slides: &[Slide],
    theirs: &[Vec<OracleParagraph>],
) -> Option<(bool, Option<String>, String)> {
    if slides.len() != theirs.len() {
        let pin = crate::pin::pin(&slides.len(), &theirs.len());
        return Some((false, Some("slide count differs".into()), pin));
    }
    let keys: Vec<(Keys, Keys)> = slides
        .iter()
        .zip(theirs)
        .map(|(s, t)| slide_keys(fact, s, t))
        .collect();
    let sparse = matches!(fact, "tab-stops" | "breaks");
    let any = |k: &Keys| k.iter().any(|(value, _)| !value.is_empty());
    if sparse && !keys.iter().any(|(a, b)| any(a) || any(b)) {
        return None;
    }
    let pin = crate::pin::pin(
        &keys.iter().map(|k| &k.0).collect::<Vec<_>>(),
        &keys.iter().map(|k| &k.1).collect::<Vec<_>>(),
    );
    for (index, (ours, theirs)) in keys.iter().enumerate() {
        if ours != theirs {
            let only = |a: &Keys, b: &Keys| a.iter().find(|x| !b.contains(x)).cloned();
            let example = format!(
                "slide {}: ours {:?} libetonyek {:?}",
                index + 1,
                only(ours, theirs),
                only(theirs, ours)
            );
            return Some((false, Some(example), pin));
        }
    }
    Some((true, None, pin))
}

#[cfg(test)]
mod tests {
    #[test]
    fn breaks_mark_tabs_line_breaks_and_extra_spaces() {
        assert_eq!(super::breaks("a\tb\u{2028}c  d e"), "TLS");
        assert_eq!(super::breaks("a\n    b\t"), "T");
        assert_eq!(super::inches(Some(19.575_44)), "0.2719in");
        assert_eq!(super::inches(Some(-0.0)), "0.0000in");
    }
}

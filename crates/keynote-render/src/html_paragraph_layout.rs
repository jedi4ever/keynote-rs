//! Paragraph layout on the page (ADR 0039): indents, line spacing in its four modes, and the
//! tab stops `tabs.js` lays tabs out on.

use std::fmt::Write as _;

use keynote::{LineSpacingMode, Paragraph, TabAlignment};

/// CSS line height of the normal (single) spacing: the browser's own `normal` differs per
/// font, Keynote's lines are about this much of the font size.
const NORMAL: f64 = 1.2;

/// `line-height` for the paragraph's spacing, when it has one. Points scale with the text in
/// shrink-to-fit boxes (`--k`).
pub(crate) fn line_height_css(paragraph: &Paragraph) -> String {
    let Some(value) = paragraph.line_spacing.filter(|v| *v > 0.0 && v.is_finite()) else {
        return String::new();
    };
    match paragraph.line_spacing_mode {
        LineSpacingMode::Relative => format!("line-height:{:.3};", value * NORMAL),
        LineSpacingMode::Exactly => format!("line-height:calc(var(--k,1)*{value}px);"),
        LineSpacingMode::AtLeast => format!("line-height:max({NORMAL}em,calc(var(--k,1)*{value}px));"),
        LineSpacingMode::Between => format!("line-height:calc({NORMAL}em + var(--k,1)*{value}px);"),
    }
}

/// Left, first-line and right indents. Keynote stores where the first line and the other
/// lines start (both from the box's inner left edge; an unset one is 0): the left indent is
/// padding, the first line is moved by the difference (dir 3 `text-long.key`: left 36 with
/// no first-line indent and stops at 11 and 36 for `tab • tab text` hanging bullets). List
/// paragraphs (`labelled`) keep their list indents.
pub(crate) fn indent_css(paragraph: &Paragraph, labelled: bool) -> String {
    let mut css = String::new();
    if !labelled {
        let left = paragraph.left_indent.filter(|v| v.is_finite()).unwrap_or(0.0);
        let first = paragraph
            .first_line_indent
            .filter(|v| v.is_finite())
            .unwrap_or(0.0);
        if left > 0.0 {
            let _ = write!(css, "padding-left:{left:.1}px;");
        }
        let shift = first - left;
        if shift.abs() >= 0.05 {
            let _ = write!(css, "text-indent:{shift:.1}px;");
        }
    }
    if let Some(right) = paragraph.right_indent.filter(|v| *v > 0.0 && v.is_finite()) {
        let _ = write!(css, "padding-right:{right:.1}px;");
    }
    css
}

/// `data-tabs` (own stops as `position kind`, kinds `l c r d`) and `data-tab` (the default
/// interval) for a paragraph holding a tab, plus a CSS `tab-size` for pages without script.
pub(crate) fn tab_attributes(paragraph: &Paragraph) -> (String, String) {
    if !paragraph.runs.iter().any(|r| r.text.contains('\t')) {
        return (String::new(), String::new());
    }
    let stops: Vec<String> = paragraph
        .tab_stops
        .iter()
        .filter(|s| s.position.is_finite())
        .map(|s| {
            let kind = match s.alignment {
                TabAlignment::Left => 'l',
                TabAlignment::Center => 'c',
                TabAlignment::Right => 'r',
                TabAlignment::Decimal => 'd',
            };
            format!("{:.2} {kind}", s.position)
        })
        .collect();
    let mut attributes = String::new();
    let mut css = String::new();
    if !stops.is_empty() {
        let _ = write!(attributes, "data-tabs=\"{}\" ", stops.join(","));
    }
    if let Some(every) = paragraph.tab_interval.filter(|v| *v > 0.0 && v.is_finite()) {
        let _ = write!(attributes, "data-tab=\"{every:.2}\" ");
        let _ = write!(css, "tab-size:{every:.2}px;");
    }
    (attributes, css)
}

/// Escaped run text with every tab in a `span.tab` for `tabs.js`.
pub(crate) fn text_with_tabs(escaped: &str) -> String {
    escaped.replace('\t', "<span class=\"tab\">\t</span>")
}
/// The empty paragraphs before `paragraph`: an empty line each, with the paragraph's
/// spacing (`css`) and in the empty paragraph's own font and size where known, else
/// the size of the text that follows.
pub(crate) fn blank_lines(paragraph: &Paragraph, css: &str, out: &mut String) {
    let next = paragraph.runs.first().and_then(|r| r.style.size);
    for index in 0..paragraph.blank_before.min(40) as usize {
        let own = paragraph.blank_styles.get(index);
        let _ = write!(out, "<p style=\"{css}");
        if let Some(size) = own.and_then(|s| s.size).or(next) {
            let _ = write!(out, "font-size:calc(var(--k,1)*{size}px);");
        }
        if let Some(font) = own.and_then(|s| s.font.as_deref()) {
            out.push_str(&crate::fonts::font_css(font));
        }
        out.push_str("\"><br></p>");
    }
}

#[cfg(test)]
#[path = "html_paragraph_layout_tests.rs"]
mod tests;

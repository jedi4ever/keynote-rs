//! One paragraph as HTML: alignment, spacing, list label, styled runs.

use std::fmt::Write as _;

use keynote::{Alignment, CharStyle, ListLabel, Paragraph};

use crate::escape::escape;
use crate::font_face::face_css;
use crate::fonts::font_css;
use crate::html_char_effects::{effects_css, lang_attribute};

pub(crate) fn paragraph_html(paragraph: &Paragraph, out: &mut String) {
    paragraph_html_marked(paragraph, None, out);
}

/// A paragraph, marked `data-p` (its index in the text) and `data-lv` (its list level)
/// when `mark` is given: the steps of a by-paragraph build (ADR 0034).
pub(crate) fn paragraph_html_marked(paragraph: &Paragraph, mark: Option<usize>, out: &mut String) {
    let mut css = match paragraph.alignment {
        Some(Alignment::Right) => "text-align:right;".to_owned(),
        Some(Alignment::Center) => "text-align:center;".to_owned(),
        Some(Alignment::Justified) => "text-align:justify;".to_owned(),
        _ => String::new(),
    };
    // Keynote adds space before and after (no collapsing): padding, not margins; it shrinks
    // with the text in shrink-to-fit boxes.
    if let Some(before) = paragraph.space_before.filter(|v| *v > 0.0) {
        let _ = write!(css, "padding-top:calc(var(--k,1)*{before}px);");
    }
    if let Some(after) = paragraph.space_after.filter(|v| *v > 0.0) {
        let _ = write!(css, "padding-bottom:calc(var(--k,1)*{after}px);");
    }
    css.push_str(&crate::html_paragraph_layout::line_height_css(paragraph));
    let (tab_marks, tab_css) = crate::html_paragraph_layout::tab_attributes(paragraph);
    css.push_str(&tab_css);
    let first = paragraph.runs.first().map(|r| &r.style);
    if let Some(size) = first.and_then(|s| s.size) {
        let _ = write!(css, "font-size:calc(var(--k,1)*{size}px);");
    }
    // Empty paragraphs before this one: empty lines of its size and spacing.
    for _ in 0..paragraph.blank_before.min(40) {
        let _ = write!(out, "<p style=\"{css}\"><br></p>");
    }
    let label = paragraph.label.as_ref().map(|label| {
        // Text starts at the stored text indent, else after the label (about its width).
        let indent = paragraph.label_indent.unwrap_or(0.0);
        let size = first.and_then(|s| s.size).unwrap_or(24.0);
        let gap = (0.6 + 0.6 * paragraph.label_scale.unwrap_or(1.0)) * size;
        let text = match (paragraph.label_width, paragraph.text_indent) {
            (Some(width), _) if width > 0.0 => indent + width * size,
            (_, Some(text)) if text > indent => text,
            _ => indent + gap,
        };
        let _ = write!(css, "padding-left:{text:.1}px;");
        label_html(paragraph, label, first, text - indent)
    });
    css.push_str(&crate::html_paragraph_layout::indent_css(
        paragraph,
        label.is_some(),
    ));
    let rtl = crate::html_direction::right_to_left(paragraph);
    let mut marks = if rtl {
        "dir=\"rtl\" ".to_owned()
    } else {
        String::new()
    };
    if rtl {
        css = crate::html_direction::mirrored(&css);
        if paragraph.alignment == Some(Alignment::Left) {
            css.insert_str(0, "text-align:left;");
        }
    }
    let label = label.map(|l| {
        if rtl {
            crate::html_direction::mirrored(&l)
        } else {
            l
        }
    });
    if let Some(index) = mark {
        let _ = write!(marks, "data-p=\"{index}\" data-lv=\"{}\" ", paragraph.level);
    }
    marks.push_str(&tab_marks);
    let _ = write!(out, "<p {marks}style=\"{css}\">{}", label.unwrap_or_default());
    for run in &paragraph.runs {
        let style = run_css(&run.style) + &effects_css(&run.style);
        let lang = lang_attribute(&run.style);
        let text = crate::html_paragraph_layout::text_with_tabs(&escape(&run.text));
        match &run.link {
            Some(link) => {
                let _ = write!(
                    out,
                    "<a href=\"{}\"{lang} style=\"{style}\">{text}</a>",
                    escape(link)
                );
            }
            None => {
                let _ = write!(out, "<span{lang} style=\"{style}\">{text}</span>");
            }
        }
    }
    out.push_str("</p>");
}

/// The label of a list paragraph: in the text flow (so baselines line up), pulled back to
/// its indent over `width`, in the first run's style, scaled.
fn label_html(paragraph: &Paragraph, label: &ListLabel, first: Option<&CharStyle>, width: f64) -> String {
    let text = match label {
        ListLabel::Bullet(text) | ListLabel::Number(text) => text.as_str(),
        ListLabel::Image(_) => "•",
    };
    let mut css = first.map(run_css).unwrap_or_default();
    if let (Some(size), Some(scale)) = (first.and_then(|s| s.size), paragraph.label_scale) {
        let _ = write!(css, "font-size:calc(var(--k,1)*{:.1}px);", size * scale);
    }
    format!(
        "<span class=\"label\" style=\"{css}margin-left:-{width:.1}px;width:{width:.1}px\">{}</span>",
        escape(text)
    )
}

fn run_css(style: &CharStyle) -> String {
    let mut css = style.font.as_deref().map(font_css).unwrap_or_default();
    if let Some(size) = style.size {
        let _ = write!(css, "font-size:calc(var(--k,1)*{size}px);");
    }
    css.push_str(&face_css(style.font.as_deref(), style.bold, style.italic));
    if let Some(c) = style.color {
        css.push_str(&crate::css_color::declarations("color", &[&c], &|paint| {
            paint(&c)
        }));
    }
    css
}

#[cfg(test)]
mod tests {
    use keynote::{CharStyle, Paragraph, Run};

    fn html(font: &str, bold: Option<bool>) -> String {
        let paragraph = Paragraph {
            runs: vec![Run {
                text: "Title".to_owned(),
                style: CharStyle {
                    font: Some(font.to_owned()),
                    size: Some(80.0),
                    bold,
                    ..CharStyle::default()
                },
                link: None,
            }],
            ..Paragraph::default()
        };
        let mut out = String::new();
        super::paragraph_html(&paragraph, &mut out);
        out
    }

    #[test]
    fn paragraph_spacing_shrinks_with_the_text() {
        let paragraph = Paragraph {
            space_before: Some(6.0),
            space_after: Some(42.0),
            ..Paragraph::default()
        };
        let mut out = String::new();
        super::paragraph_html(&paragraph, &mut out);
        assert!(out.contains("padding-top:calc(var(--k,1)*6px);"), "{out}");
        assert!(out.contains("padding-bottom:calc(var(--k,1)*42px);"), "{out}");
    }

    #[test]
    fn runs_carry_their_effects_and_language() {
        let mut paragraph = Paragraph::default();
        let mut style = CharStyle::default();
        style.effects.underline = Some(keynote::TextLine::Single);
        style.effects.language = Some("fr".to_owned());
        paragraph.runs.push(Run {
            text: "souligné".to_owned(),
            style,
            link: None,
        });
        let mut out = String::new();
        super::paragraph_html(&paragraph, &mut out);
        assert!(
            out.contains("<span lang=\"fr\" style=\"text-decoration-line:underline;\">"),
            "{out}"
        );
    }

    #[test]
    fn a_cleared_bold_flag_keeps_the_medium_face() {
        let out = html("HelveticaNeue-Medium", Some(false));
        assert!(
            out.contains("font-weight:500;") && !out.contains("font-weight:400"),
            "{out}"
        );
    }
}

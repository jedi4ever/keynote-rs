//! The label in front of a list paragraph (ADR 0047): a bullet or number in the text flow
//! (so baselines line up) pulled back to its indent; a picture bullet as the stored
//! picture, or as a drawn stand-in for a picture of Keynote's own theme.

use std::fmt::Write as _;

use keynote::{CharStyle, ListLabel, Master, Paragraph, Slide};

use crate::escape::escape;

/// A stored picture bullet is drawn this tall, in ems of the label (the text size times the
/// label scale).
const PICTURE_HEIGHT: f64 = 0.8;

/// Package entries of the stored picture bullets on `slide` and its `master`.
pub(crate) fn picture_entries(slide: &Slide, master: Option<&Master>) -> Vec<String> {
    let blocks = slide
        .text
        .iter()
        .chain(master.into_iter().flat_map(|m| m.text.iter()));
    let labels = blocks
        .flat_map(|b| b.styled.iter())
        .filter_map(|p| p.label.as_ref());
    labels
        .filter_map(|label| match label {
            ListLabel::Image(Some(entry)) => Some(entry.clone()),
            _ => None,
        })
        .collect()
}

/// The label `<span>`: `width` points wide, pulled back over its indent. `url` gives the
/// address of a package entry (no picture is drawn without it).
pub(crate) fn label_html(
    paragraph: &Paragraph,
    label: &ListLabel,
    first: Option<&CharStyle>,
    (width, ems): (f64, bool),
    url: Option<&dyn Fn(&str) -> String>,
) -> String {
    let size = first.and_then(|s| s.size);
    let scale = paragraph.label_scale.unwrap_or(1.0);
    let mut css = first.map(crate::html_paragraph::run_css).unwrap_or_default();
    if let Some(font) = &paragraph.label_font {
        css.push_str(&crate::fonts::font_css(font));
    }
    if let Some(c) = &paragraph.label_color {
        css.push_str(&crate::css_color::declarations("color", &[c], &|paint| paint(c)));
    }
    if let (Some(size), Some(scale)) = (size, paragraph.label_scale) {
        let _ = write!(css, "font-size:calc(var(--k,1)*{:.1}px);", size * scale);
        // A scaled text label keeps its middle at the text's (ADR 0047).
        let raise = crate::label_stand_in::MIDDLE * size * (1.0 - scale);
        if raise.abs() >= 0.05 && matches!(label, ListLabel::Bullet(_) | ListLabel::Number(_)) {
            let _ = write!(css, "vertical-align:calc(var(--k,1)*{raise:.1}px);");
        }
    }
    let text_em = size.unwrap_or(24.0);
    let em = text_em * scale;
    let (mark, content) = match label {
        ListLabel::Bullet(text) | ListLabel::Number(text) => (String::new(), escape(text)),
        ListLabel::Image(Some(entry)) if url.is_some() => {
            let src = escape(&url.map(|u| u(entry)).unwrap_or_default());
            let height = em * PICTURE_HEIGHT;
            let raise = crate::label_stand_in::MIDDLE * text_em - height / 2.0;
            (
                " data-label=\"picture\"".to_owned(),
                format!(
                    "<img alt=\"\" src=\"{src}\" style=\"height:calc(var(--k,1)*{height:.1}px);\
                     width:auto;vertical-align:calc(var(--k,1)*{raise:.1}px)\">"
                ),
            )
        }
        ListLabel::Image(_) => match paragraph.label_asset.as_deref() {
            Some(asset) => match crate::label_stand_in::svg(asset, em, text_em) {
                Some(svg) => (
                    format!(" data-label=\"theme\" data-asset=\"{}\"", escape(asset)),
                    svg,
                ),
                None => (
                    format!(" data-label=\"dot\" data-asset=\"{}\"", escape(asset)),
                    "•".to_owned(),
                ),
            },
            None => (" data-label=\"dot\"".to_owned(), "•".to_owned()),
        },
    };
    let place = if ems {
        format!("margin-left:calc(var(--k,1)*-{width:.1}px);min-width:calc(var(--k,1)*{width:.1}px)")
    } else {
        format!("margin-left:-{width:.1}px;min-width:{width:.1}px")
    };
    format!("<span class=\"label\"{mark} style=\"{css}{place}\">{content}</span>")
}

/// `padding-left` of a list paragraph: the label indent (points) plus the label's `width`,
/// which shrinks with the text when it is stored in ems (`ems`).
pub(crate) fn text_start_css(indent: f64, width: f64, ems: bool) -> String {
    match (ems, indent.abs() < 0.05) {
        (false, _) => format!("padding-left:{:.1}px;", indent + width),
        (true, true) => format!("padding-left:calc(var(--k,1)*{width:.1}px);"),
        (true, false) => format!("padding-left:calc({indent:.1}px + var(--k,1)*{width:.1}px);"),
    }
}

#[cfg(test)]
#[path = "html_label_tests.rs"]
mod tests;

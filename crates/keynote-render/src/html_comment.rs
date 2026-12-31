//! Comments on the page (ADR 0043): a numbered pin per comment at the top left of its
//! stored place (the note's frame, or the object it is on), in the comment's colour, and
//! the list with author, time and what it is on for the viewer's info pane. `STYLE` hides
//! the pins, so printed and exported pages never show them; the viewer's CSS shows them
//! and `C` switches them off and on.

use std::fmt::Write;

use keynote::{Comment, Slide};

use crate::escape::escape;

/// Keynote's default note yellow, for comments that store no colour.
const DEFAULT_COLOR: &str = "rgba(250,240,90,1)";

fn color_css(comment: &Comment) -> String {
    comment
        .color
        .as_ref()
        .map_or_else(|| DEFAULT_COLOR.to_owned(), crate::css_color::rgba)
}

/// One `div.comment` per comment with a place, holding its pin; the pin's tooltip is the
/// heading and the text.
pub(crate) fn markers_html(slide: &Slide, out: &mut String) {
    for (index, comment) in slide.comments.iter().enumerate() {
        let Some(f) = comment.frame else {
            continue;
        };
        let heading = comment.heading();
        let mut tip = comment.paragraphs.join("\n");
        if !heading.is_empty() {
            tip = format!("{heading}:\n{tip}");
        }
        let _ = write!(
            out,
            "<div class=\"comment\" style=\"left:{}px;top:{}px;width:{}px;height:{}px;--c:{}\">\
<span class=\"comment-pin\" title=\"{}\">{}</span></div>",
            f.x,
            f.y,
            f.width,
            f.height,
            color_css(comment),
            escape(tip.trim_end()).replace('\n', "&#10;"),
            index + 1
        );
    }
}

/// The comments for the info pane, numbered like the pins: colour swatch, author, time,
/// what it is on, then the paragraphs.
pub(crate) fn list_html(slide: &Slide, out: &mut String) {
    if slide.comments.is_empty() {
        return;
    }
    out.push_str("<h3>Comments</h3><ol class=\"comments\">");
    for comment in &slide.comments {
        let _ = write!(out, "<li style=\"--c:{}\">", color_css(comment));
        let heading = comment.heading();
        if !heading.is_empty() {
            let _ = write!(out, "<span class=\"comment-heading\">{}</span>", escape(&heading));
        }
        for paragraph in &comment.paragraphs {
            let _ = write!(out, "<p>{}</p>", escape(paragraph));
        }
        if comment.paragraphs.is_empty() {
            out.push_str("<p class=\"empty\">(empty)</p>");
        }
        out.push_str("</li>");
    }
    out.push_str("</ol>");
}

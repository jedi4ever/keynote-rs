use std::fmt::Write;

use keynote::{Alignment, CharStyle, Frame, ListLabel, Paragraph, Presentation, Size, Slide, TextBlock};

use crate::escape::escape;
use crate::fonts::font_css;
use crate::html_fill::{fill_css, rgba};
use crate::html_media::media_html;
use crate::html_table::table_html;

/// Slides fall back to 1024 x 768 when the size is not stored.
const DEFAULT_SIZE: Size = Size {
    width: 1024.0,
    height: 768.0,
};

/// Styles for slides (frames, text boxes, media, tables).
pub const STYLE: &str = "body{margin:0;background:#333;font-family:sans-serif}\
.deck{container-type:size;height:100vh;overflow:auto;box-sizing:border-box;padding:16px 0}\
.frame{container-type:inline-size;position:relative;margin:0 auto 24px;box-shadow:0 2px 12px #000a;overflow:hidden;\
width:min(calc(100cqw - 32px),calc((100cqh - 32px) * var(--r)))}\
.slide-notes,.slide-meta,.thumb-overlay{display:none}\
.slide{position:absolute;left:0;top:0;overflow:hidden;background:#fff;transform-origin:0 0}\
.box{position:absolute;box-sizing:border-box;margin:0;white-space:pre-wrap;overflow-wrap:break-word}\
.box p{margin:0}.box .label{display:inline-block;white-space:nowrap;line-height:0}.auto{width:max-content}\
.media{position:absolute;overflow:hidden}.media img,.media video{position:absolute;object-fit:fill}\
table.kn{position:absolute;border-collapse:collapse;table-layout:fixed}\
table.kn td{border:1px solid #999;padding:2px 4px;font-size:14px;overflow:hidden}\
";

/// One slide: a `div.frame` (id `sN`, N from 1) holding the scaled `section.slide` and,
/// hidden, its notes (`div.slide-notes`) and info (`div.slide-meta`); empty out of range. Pictures and
/// movies come first (Keynote draws them in stored order; text usually sits on top).
#[must_use]
pub fn slide_html(deck: &Presentation, index: usize, url: &dyn Fn(&str) -> String) -> String {
    let Some(slide) = deck.slides().get(index) else {
        return String::new();
    };
    let size = deck.slide_size().unwrap_or(DEFAULT_SIZE);
    let background = slide
        .background
        .as_ref()
        .map(|f| fill_css(f, url))
        .unwrap_or_default();
    // The frame fits the window (width and height, minus the page's margins) and keeps the
    // slide's aspect ratio; the slide scales to it: `tan(atan2(a, b))` is a / b for lengths.
    let (w, h) = (size.width, size.height);
    let mut out = format!(
        "<div class=\"frame{skipped}\" id=\"s{number}\" data-slide=\"{number}\" style=\"--r:{ratio};aspect-ratio:{w} / {h}\">\
<section class=\"slide\" style=\"width:{w}px;height:{h}px;transform:scale(tan(atan2(100cqw,{w}px)));{}\">",
        escape(&background),
        ratio = w / h.max(1.0),
        number = index + 1,
        skipped = if slide.skipped { " skipped" } else { "" },
    );
    // The master's objects lie under the slide's own.
    if let Some(master) = slide.master.and_then(|m| deck.masters().get(m)) {
        for media in &master.media {
            media_html(media, url, &mut out);
        }
        for block in &master.text {
            block_html(block, &mut out);
        }
    }
    slide_content(slide, url, &mut out);
    out.push_str("</section>");
    if let Some(entry) = &slide.thumbnail {
        let _ = write!(
            out,
            "<img class=\"thumb-overlay\" alt=\"\" loading=\"lazy\" src=\"{}\">",
            escape(&url(entry))
        );
    }
    crate::html_meta::notes_html(slide, &mut out);
    crate::html_meta::meta_html(deck, index, url, &mut out);
    out.push_str("</div>");
    out
}

fn slide_content(slide: &Slide, url: &dyn Fn(&str) -> String, out: &mut String) {
    for media in &slide.media {
        media_html(media, url, out);
    }
    for block in &slide.text {
        block_html(block, out);
    }
    for table in &slide.tables {
        out.push_str(&table_html(table));
    }
}

/// Position and size; auto-growing text boxes store a zero size and are sized by the browser.
pub(crate) fn frame_css(frame: Option<&Frame>) -> (String, bool) {
    match frame {
        Some(f) if f.width <= 0.0 => (format!("left:{}px;top:{}px;", f.x, f.y), true),
        Some(f) => (
            format!(
                "left:{}px;top:{}px;width:{}px;min-height:{}px;",
                f.x, f.y, f.width, f.height
            ),
            false,
        ),
        None => ("position:relative;".to_owned(), false),
    }
}

fn block_html(block: &TextBlock, out: &mut String) {
    let (css, auto) = frame_css(block.frame.as_ref());
    let class = if auto { "box auto" } else { "box" };
    let _ = write!(out, "<div class=\"{class}\" style=\"{css}\">");
    for paragraph in &block.styled {
        paragraph_html(paragraph, out);
    }
    out.push_str("</div>");
}

fn paragraph_html(paragraph: &Paragraph, out: &mut String) {
    let mut css = match paragraph.alignment {
        Some(Alignment::Right) => "text-align:right;".to_owned(),
        Some(Alignment::Center) => "text-align:center;".to_owned(),
        Some(Alignment::Justified) => "text-align:justify;".to_owned(),
        _ => String::new(),
    };
    // Keynote adds space before and after (no collapsing): padding, not margins.
    if let Some(before) = paragraph.space_before.filter(|v| *v > 0.0) {
        let _ = write!(css, "padding-top:{before}px;");
    }
    if let Some(after) = paragraph.space_after.filter(|v| *v > 0.0) {
        let _ = write!(css, "padding-bottom:{after}px;");
    }
    if let Some(spacing) = paragraph.line_spacing.filter(|v| *v > 0.0) {
        let _ = write!(css, "line-height:{:.3};", spacing * 1.2);
    }
    let first = paragraph.runs.first().map(|r| &r.style);
    if let Some(size) = first.and_then(|s| s.size) {
        let _ = write!(css, "font-size:{size}px;");
    }
    let label = paragraph.label.as_ref().map(|label| {
        // Text starts at the stored text indent, else after the label (about its width).
        let indent = paragraph.label_indent.unwrap_or(0.0);
        let size = first.and_then(|s| s.size).unwrap_or(24.0);
        let gap = (0.6 + 0.6 * paragraph.label_scale.unwrap_or(1.0)) * size;
        let text = paragraph
            .text_indent
            .filter(|t| *t > indent)
            .unwrap_or(indent + gap);
        let _ = write!(css, "padding-left:{text:.1}px;");
        label_html(paragraph, label, first, text - indent)
    });
    let _ = write!(out, "<p style=\"{css}\">{}", label.unwrap_or_default());
    for run in &paragraph.runs {
        let style = run_css(&run.style);
        let text = escape(&run.text);
        match &run.link {
            Some(link) => {
                let _ = write!(out, "<a href=\"{}\" style=\"{style}\">{text}</a>", escape(link));
            }
            None => {
                let _ = write!(out, "<span style=\"{style}\">{text}</span>");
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
        let _ = write!(css, "font-size:{:.1}px;", size * scale);
    }
    format!(
        "<span class=\"label\" style=\"{css}margin-left:-{width:.1}px;width:{width:.1}px\">{}</span>",
        escape(text)
    )
}

fn run_css(style: &CharStyle) -> String {
    let mut css = style.font.as_deref().map(font_css).unwrap_or_default();
    if let Some(size) = style.size {
        let _ = write!(css, "font-size:{size}px;");
    }
    match style.bold {
        Some(true) => css.push_str("font-weight:700;"),
        Some(false) => css.push_str("font-weight:400;"),
        None => {}
    }
    if style.italic == Some(true) {
        css.push_str("font-style:italic;");
    }
    if let Some(c) = style.color {
        let _ = write!(css, "color:{};", rgba(&c));
    }
    css
}

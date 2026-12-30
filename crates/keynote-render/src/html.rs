use std::fmt::Write;

use keynote::{Alignment, CharStyle, Frame, Paragraph, Presentation, Size, Slide, TextBlock};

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
.box p{margin:0}.auto{width:max-content}\
.media{position:absolute;overflow:hidden}.media img,.media video{position:absolute;object-fit:fill}\
table.kn{position:absolute;border-collapse:collapse;table-layout:fixed}\
table.kn td{border:1px solid #999;padding:2px 4px;font-size:14px;overflow:hidden}\
";

/// A whole deck as one HTML page, slides one below the other, with keyboard navigation and
/// present mode from `viewer.js` next to it ([`crate::VIEWER_JS`]). `url` maps a package
/// entry (a picture or movie) to the URL the page loads it from.
#[must_use]
pub fn deck_html(deck: &Presentation, title: &str, url: &dyn Fn(&str) -> String) -> String {
    format!(
        "<!doctype html><html><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width\">\
<title>{}</title><style>{STYLE}{}</style></head><body><main class=\"deck\">{}</main>\
<script src=\"viewer.js\" defer></script></body></html>",
        escape(title),
        crate::VIEWER_CSS,
        slides_html(deck, url)
    )
}

/// Every slide's frame (see [`slide_html`]), in order.
#[must_use]
pub fn slides_html(deck: &Presentation, url: &dyn Fn(&str) -> String) -> String {
    (0..deck.slides().len())
        .map(|index| slide_html(deck, index, url))
        .collect()
}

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
    let align = match paragraph.alignment {
        Some(Alignment::Right) => "text-align:right",
        Some(Alignment::Center) => "text-align:center",
        Some(Alignment::Justified) => "text-align:justify",
        _ => "",
    };
    let _ = write!(out, "<p style=\"{align}\">");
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

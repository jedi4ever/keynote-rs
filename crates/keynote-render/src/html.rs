use std::fmt::Write;

use keynote::{Presentation, Size, Slide, TextBlock};

use crate::escape::escape;
use crate::html_fill::fill_css;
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
.box{position:absolute;box-sizing:border-box;margin:0;white-space:pre-wrap;overflow-wrap:break-word;display:flex;flex-direction:column}\
.box.auto{white-space:pre}.box>.flow{flex:none}.box.middle{justify-content:center}.box.bottom{justify-content:flex-end}\
.box p{margin:0}.box .label{display:inline-block;white-space:nowrap;line-height:0}.auto{width:max-content}\
.media{position:absolute;overflow:hidden}.shape{position:absolute;pointer-events:none}.shape-fill,.shape svg{position:absolute;left:0;top:0;width:100%;height:100%}.shape svg{overflow:visible}.media img,.media video{position:absolute;object-fit:fill}\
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
        for shape in &master.shapes {
            crate::html_shape::shape_html(shape, url, &mut out);
        }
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
    // Shapes first: most are boxes behind text and pictures (z-order is not read yet).
    for shape in &slide.shapes {
        crate::html_shape::shape_html(shape, url, out);
    }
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

fn block_html(block: &TextBlock, out: &mut String) {
    let opacity = crate::html_media::opacity_css(block.opacity);
    let (css, class) = crate::html_text_box::box_css(block);
    let _ = write!(
        out,
        "<div class=\"{class}\" style=\"{css}{opacity}\"><div class=\"flow\">"
    );
    for paragraph in &block.styled {
        crate::html_paragraph::paragraph_html(paragraph, out);
    }
    out.push_str("</div></div>");
}

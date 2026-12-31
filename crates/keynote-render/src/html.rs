use std::fmt::Write;

use keynote::{Layer, Presentation, Size, Slide, TextBlock};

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
pub const STYLE: &str = concat!(
    include_str!("fonts.css"),
    include_str!("script_fonts.css"),
    "body{margin:0;background:#333;font-family:sans-serif}\
.deck{container-type:size;height:100vh;overflow:auto;box-sizing:border-box;padding:16px 0}\
.frame{container-type:inline-size;position:relative;margin:0 auto 24px;box-shadow:0 2px 12px #000a;overflow:hidden;\
width:min(calc(100cqw - 32px),calc((100cqh - 32px) * var(--r)))}\
.slide-notes,.slide-meta,.thumb-overlay{display:none}.comment{display:none}\
.slide{position:absolute;left:0;top:0;overflow:hidden;background:#fff;transform-origin:0 0}\
.box{position:absolute;box-sizing:border-box;margin:0;white-space:pre-wrap;overflow-wrap:break-word;display:flex;flex-direction:column}\
.box.auto{white-space:pre-wrap}.box>.flow{flex:none}.flow>p:first-child{padding-top:0!important}.flow>p:last-child{padding-bottom:0!important}.box.middle{justify-content:center}.box.bottom{justify-content:flex-end}\
.box p{margin:0}.box .label{display:inline-block;white-space:nowrap;line-height:0}.auto{width:max-content}\
.media{position:absolute;overflow:hidden}.shape{position:absolute;pointer-events:none}.shape-fill,.shape svg{position:absolute;left:0;top:0;width:100%;height:100%}.shape svg{overflow:visible}.media img,.media video{position:absolute;object-fit:fill}\
table.kn{position:absolute;border-collapse:collapse;table-layout:fixed}\
table.kn td{border:1px solid #999;padding:2px 4px;font-size:14px;overflow:hidden;white-space:pre-wrap;overflow-wrap:break-word}table.kn p{margin:0}table.kn .label{display:inline-block;white-space:nowrap;line-height:0}\
.chart{position:absolute}.chart svg{position:absolute;left:0;top:0;overflow:visible}\
"
);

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
        "<div class=\"frame{skipped}\" id=\"s{number}\" data-slide=\"{number}\"{depth}{anim} style=\"{indent}--r:{ratio};aspect-ratio:{w} / {h}\">\
<section class=\"slide\" style=\"--sw:{w}px;width:{w}px;height:{h}px;transform:scale(tan(atan2(100cqw,{w}px)));{}\">",
        escape(&background),
        ratio = w / h.max(1.0),
        number = index + 1,
        skipped = if slide.skipped { " skipped" } else { "" },
        anim = crate::html_builds::anim_attribute(slide),
        depth = crate::html_show::depth_attribute(slide.depth),
        indent = crate::html_show::depth_style(slide.depth),
    );
    // The master's objects lie under the slide's own.
    if let Some(master) = slide.master.and_then(|m| deck.masters().get(m)) {
        layers(
            &master.order,
            &master.shapes,
            &master.media,
            &master.text,
            &[],
            &[],
            (url, &[]),
            &mut out,
        );
    }
    slide_content(slide, url, &mut out);
    crate::html_comment::markers_html(slide, &mut out);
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
    layers(
        &slide.order,
        &slide.shapes,
        &slide.media,
        &slide.text,
        &slide.tables,
        &slide.charts,
        (url, &crate::html_builds::targets(slide)),
        out,
    );
}

/// Entry URLs, and the objects builds animate (wrapped for the viewer).
type UrlsAndBuilt<'a> = (&'a dyn Fn(&str) -> String, &'a [Layer]);

/// Objects in drawing order when known, else shapes, media, text, tables, charts.
#[allow(clippy::too_many_arguments)] // one list per kind of object, as on `Slide`
fn layers(
    order: &[Layer],
    shapes: &[keynote::Shape],
    media: &[keynote::Media],
    text: &[TextBlock],
    tables: &[keynote::Table],
    charts: &[keynote::Chart],
    (url, built): UrlsAndBuilt<'_>,
    out: &mut String,
) {
    let fallback: Vec<Layer>;
    let order = if order.is_empty() {
        fallback = (0..shapes.len())
            .map(Layer::Shape)
            .chain((0..media.len()).map(Layer::Media))
            .chain((0..text.len()).map(Layer::Text))
            .chain((0..tables.len()).map(Layer::Table))
            .chain((0..charts.len()).map(Layer::Chart))
            .collect();
        &fallback
    } else {
        order
    };
    // Paint of a shape that grows with the text box drawn next (`html_grown_box`).
    let mut paint: Option<String> = None;
    for (k, layer) in order.iter().enumerate() {
        // A built object is wrapped (without a box of its own) for the viewer to animate.
        let wrap = built.contains(layer);
        if let Layer::Shape(i) = *layer {
            paint = crate::html_grown_box::grown_paint(shapes, i, order.get(k + 1), text, url);
            if paint.is_some() {
                continue;
            }
        }
        if wrap {
            let name = crate::html_builds::layer_name(*layer);
            let _ = write!(
                out,
                "<div class=\"layer\" data-layer=\"{name}\" style=\"display:contents\">"
            );
        }
        match *layer {
            Layer::Shape(i) => shapes
                .get(i)
                .iter()
                .for_each(|s| crate::html_shape::shape_html(s, url, out)),
            Layer::Media(i) => media.get(i).iter().for_each(|m| media_html(m, url, out)),
            Layer::Text(i) => text
                .get(i)
                .iter()
                .for_each(|b| block_html(b, wrap, paint.take().as_deref(), out)),
            Layer::Table(i) => tables
                .get(i)
                .iter()
                .for_each(|t| out.push_str(&table_html(t, url))),
            Layer::Chart(i) => charts
                .get(i)
                .iter()
                .for_each(|c| crate::html_chart::chart_html(c, url, out)),
        }
        if wrap {
            out.push_str("</div>");
        }
    }
}

/// A text box (built: paragraphs marked for builds; `paint`: a grown shape's fill).
fn block_html(block: &TextBlock, built: bool, paint: Option<&str>, out: &mut String) {
    let opacity = crate::html_media::opacity_css(block.opacity);
    let (css, class) = crate::html_text_box::box_css(block);
    let css = match paint {
        Some(p) => crate::html_grown_box::with_paint(&css, &class, p),
        None => css,
    };
    let flow = crate::html_text_box::flow_css(block);
    let flow = if flow.is_empty() {
        String::new()
    } else {
        format!(" style=\"{flow}\"")
    };
    let _ = write!(
        out,
        "<div class=\"{class}\" style=\"{css}{opacity}\"><div class=\"flow\"{flow}>"
    );
    for (index, paragraph) in block.styled.iter().enumerate() {
        let mark = built.then_some(index);
        crate::html_paragraph::paragraph_html_marked(paragraph, mark, out);
    }
    out.push_str("</div></div>");
}

//! One slide: background, the master's objects then the slide's in drawing order, notes,
//! hidden; builds, transitions, comments and charts counted as not carried over.

use keynote::{Layer, Master, Slide, TextBlock};
use pptx_writer::Item;

use crate::context::Context;
use crate::Loss;

pub(crate) fn slide(s: &Slide, master: Option<&Master>, cx: &mut Context) -> pptx_writer::Slide {
    let mut out = pptx_writer::Slide::new().hidden(s.skipped);
    let (background, underlay) = crate::background::background(s.background.as_ref(), cx);
    out.background = background;
    out.items.extend(underlay);
    if let Some(m) = master {
        let order = order_or_default(&m.order, m.shapes.len(), m.media.len(), m.text.len(), 0, 0);
        let kinds = Kinds {
            shapes: &m.shapes,
            media: &m.media,
            text: &m.text,
            tables: &[],
        };
        out.items.extend(layers(&order, &kinds, cx));
    }
    let order = order_or_default(
        &s.order,
        s.shapes.len(),
        s.media.len(),
        s.text.len(),
        s.tables.len(),
        s.charts.len(),
    );
    let kinds = Kinds {
        shapes: &s.shapes,
        media: &s.media,
        text: &s.text,
        tables: &s.tables,
    };
    out.items.extend(layers(&order, &kinds, cx));
    cx.left_out.add(Loss::Chart, s.charts.len());
    cx.left_out.add(Loss::Build, s.builds.len());
    cx.left_out
        .add(Loss::Transition, usize::from(s.transition.is_some()));
    cx.left_out.add(Loss::Comment, s.comments.len());
    let notes: Vec<&str> = s.notes.iter().map(String::as_str).collect();
    if !notes.is_empty() {
        out.notes = Some(notes.join("\n"));
    }
    out
}

/// The object lists a drawing order points into.
struct Kinds<'a> {
    shapes: &'a [keynote::Shape],
    media: &'a [keynote::Media],
    text: &'a [TextBlock],
    tables: &'a [keynote::Table],
}

/// The stored order, else shapes, media, text, tables, charts (as the renderer does).
fn order_or_default(
    order: &[Layer],
    shapes: usize,
    media: usize,
    text: usize,
    tables: usize,
    charts: usize,
) -> Vec<Layer> {
    if !order.is_empty() {
        return order.to_vec();
    }
    (0..shapes)
        .map(Layer::Shape)
        .chain((0..media).map(Layer::Media))
        .chain((0..text).map(Layer::Text))
        .chain((0..tables).map(Layer::Table))
        .chain((0..charts).map(Layer::Chart))
        .collect()
}

fn layers(order: &[Layer], kinds: &Kinds, cx: &mut Context) -> Vec<Item> {
    let mut items = Vec::new();
    // A shape of height 0 that grows with the text box after it paints that box.
    let mut grown: Option<&keynote::Shape> = None;
    for (k, layer) in order.iter().enumerate() {
        match *layer {
            Layer::Shape(i) => {
                let Some(shape) = kinds.shapes.get(i) else {
                    continue;
                };
                let next = match order.get(k + 1) {
                    Some(&Layer::Text(j)) => kinds.text.get(j),
                    _ => None,
                };
                if crate::text_box::grows_with(shape, next) {
                    grown = Some(shape);
                    continue;
                }
                items.extend(crate::shape::shape(shape, cx));
            }
            Layer::Media(i) => items.extend(kinds.media.get(i).and_then(|m| crate::picture::media(m, cx))),
            Layer::Text(i) => {
                let paint = grown.take();
                items.extend(
                    kinds
                        .text
                        .get(i)
                        .and_then(|b| crate::text_box::text_box(b, paint, cx)),
                );
            }
            Layer::Table(i) => items.extend(kinds.tables.get(i).and_then(|t| crate::table::table(t, cx))),
            Layer::Chart(_) => {}
        }
    }
    items
}

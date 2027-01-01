//! The objects of a Keynote 2-5 page (a slide's or a master's layers), in drawing order.
//! Each drawable adds its shapes, pictures, text and tables; a drawable stored later is
//! drawn on top (facts: `docs/format/apxl.md`, "Themes and masters").

use crate::apxl_drawables::Context;
use crate::apxl_media::collect_media;
use crate::apxl_shape::collect_shapes;
use crate::xml_tree::Element;
use crate::{Chart, KeynoteError, Layer, Media, Shape, Table, TextBlock};

/// What a page holds, with its drawing order (back to front).
#[derive(Default)]
pub(crate) struct PageContent {
    pub text: Vec<TextBlock>,
    pub tables: Vec<Table>,
    pub media: Vec<Media>,
    pub shapes: Vec<Shape>,
    pub order: Vec<Layer>,
    pub charts: Vec<Chart>,
}

impl PageContent {
    /// Adds one drawable. Within it, shapes come first, then pictures, text and tables (a
    /// shape's own text lies on the shape) and charts. Returns the layers it made.
    pub(crate) fn add(
        &mut self,
        context: &Context<'_, '_>,
        drawable: &Element,
    ) -> Result<Vec<Layer>, KeynoteError> {
        let (first, charts) = (self.order.len(), self.charts.len());
        let start = (
            self.shapes.len(),
            self.media.len(),
            self.text.len(),
            self.tables.len(),
        );
        collect_shapes(context, drawable, &mut self.shapes);
        self.shapes
            .extend(crate::apxl_placeholder_fill::painted(context, drawable));
        collect_media(context, drawable, &mut self.media);
        let blocks = context.drawable_blocks(drawable);
        self.text.extend(blocks.into_iter().filter(|b| !b.is_empty()));
        context.collect_tables(drawable, &mut self.tables)?;
        self.order.extend((start.0..self.shapes.len()).map(Layer::Shape));
        self.order.extend((start.1..self.media.len()).map(Layer::Media));
        self.order.extend((start.2..self.text.len()).map(Layer::Text));
        self.order.extend((start.3..self.tables.len()).map(Layer::Table));
        crate::apxl_chart::collect_charts(context, drawable, &mut self.charts);
        self.order.extend((charts..self.charts.len()).map(Layer::Chart));
        Ok(self.order[first..].to_vec())
    }

    /// Adds text blocks drawn above everything so far (Keynote 1-3 outline text).
    pub(crate) fn add_text(&mut self, blocks: impl IntoIterator<Item = TextBlock>) {
        for block in blocks.into_iter().filter(|b| !b.is_empty()) {
            self.order.push(Layer::Text(self.text.len()));
            self.text.push(block);
        }
    }
}

/// The drawables of the page layers of `holder` (`page/layers/layer`) whose type
/// (`type/string`) passes `keep`, in order.
pub(crate) fn layer_drawables(holder: &Element, keep: impl Fn(Option<&str>) -> bool) -> Vec<&Element> {
    let Some(page) = holder.child("page") else {
        return Vec::new();
    };
    let mut layers = Vec::new();
    page.find_all("layer", &mut layers);
    layers
        .into_iter()
        .filter(|layer| {
            keep(
                layer
                    .child("type")
                    .and_then(|t| t.find("string")?.attribute("string")),
            )
        })
        .filter_map(|layer| layer.child("drawables"))
        .flat_map(Element::elements)
        .collect()
}

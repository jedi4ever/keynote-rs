//! Keynote 1 slides and masters (facts: `docs/format/apxl1.md`): the objects in a
//! `drawables` list, back to front, styled by their prototypes; the bullet outline drawn
//! where the `title` and `body` elements are listed; the `background-fill-style`.

use iwork_core::Limits;

use crate::apxl1_objects::{image, line, shape, text_box};
use crate::apxl1_props::{fill, Chain};
use crate::apxl_page::PageContent;
use crate::xml_tree::Element;
use crate::{Fill, KeynoteError, Layer, TextLayout, VerticalAlign};

/// What Keynote 1 objects are read against: the theme and the slide's master.
pub(crate) struct Keynote1<'a, 'l> {
    pub theme: Option<&'a Element>,
    pub master: Option<&'a Element>,
    pub limits: &'l Limits,
}

impl<'a> Keynote1<'a, '_> {
    /// `element` then the `prototype-drawables` of its kind: the master's, then the theme's.
    pub(crate) fn chain(&self, element: &'a Element) -> Chain<'a> {
        let mut chain = vec![element];
        for holder in [self.master, self.theme].into_iter().flatten() {
            chain.extend(
                holder
                    .child("prototype-drawables")
                    .and_then(|p| p.child(&element.name)),
            );
        }
        Chain(chain)
    }

    /// The master's `prototype-bullets/bullet` of `level`.
    pub(crate) fn master_bullet(&self, level: usize) -> Option<&'a Element> {
        let level = level.to_string();
        self.master?
            .child("prototype-bullets")?
            .elements()
            .find(|b| b.attribute("level") == Some(level.as_str()))
    }

    /// The `prototype-data` of the `Sticks` (table) prototype plug-ins: master's, theme's.
    pub(crate) fn table_defaults(&self) -> Vec<&'a Element> {
        let of = |holder: &'a Element| {
            holder
                .child("prototype-plugins")?
                .elements()
                .find(|p| p.attribute("key") == Some("Sticks"))?
                .child("prototype-data")
        };
        [self.master, self.theme]
            .into_iter()
            .flatten()
            .filter_map(of)
            .collect()
    }
}

/// Whether `slide` is stored the Keynote 1 way: it names its master with
/// `master-slide-id`, or holds `drawables` or `bullet`s and no `page`.
pub(crate) fn is_keynote_1(slide: &Element) -> bool {
    let bullets = slide
        .child("bullets")
        .is_some_and(|b| b.elements().any(|e| e.name == "bullet"));
    let parts = slide.child("page").is_none() && (slide.child("drawables").is_some() || bullets);
    slide.attribute("master-slide-id").is_some() || parts
}

/// The background: the holder's own `background-fill-style`, else its master's.
pub(crate) fn background<'a>(k1: &Keynote1<'a, '_>, holder: &'a Element) -> Option<Fill> {
    let own = holder.child("background-fill-style");
    fill(own.or_else(|| k1.master?.child("background-fill-style"))?)
}

/// Where the outline text goes in the drawing order.
enum Slot {
    Layer(Layer),
    Outline(usize),
}

/// The objects of `holder` (a slide, or a master when `slide` is false: its title, body and
/// page number are prompts, not drawn). Text keeps its stored order (text boxes, then the
/// title, then the body); `order` is the drawing order.
pub(crate) fn page<'a>(
    k1: &Keynote1<'a, '_>,
    holder: &'a Element,
    slide: bool,
) -> Result<PageContent, KeynoteError> {
    let mut content = PageContent::default();
    let mut slots = Vec::new();
    let drawables = holder.child("drawables").into_iter().flat_map(Element::elements);
    for drawable in drawables {
        match drawable.name.as_str() {
            "title" if slide => slots.push(Slot::Outline(0)),
            "body" if slide => slots.push(Slot::Outline(1)),
            "textbox" => {
                let block = text_box(k1, drawable);
                if !block.is_empty() {
                    slots.push(Slot::Layer(Layer::Text(content.text.len())));
                    content.text.push(block);
                }
            }
            "shape" | "line" => {
                let made = if drawable.name == "shape" {
                    shape(k1, drawable)
                } else {
                    line(k1, drawable)
                };
                if let Some(made) = made {
                    slots.push(Slot::Layer(Layer::Shape(content.shapes.len())));
                    content.shapes.push(made);
                }
            }
            "image" => {
                slots.push(Slot::Layer(Layer::Media(content.media.len())));
                content.media.push(image(k1, drawable));
            }
            "plugin" => {
                if let Some(table) = crate::apxl1_table::table(k1, drawable)? {
                    slots.push(Slot::Layer(Layer::Table(content.tables.len())));
                    content.tables.push(table);
                }
            }
            _ => {}
        }
    }
    let mut outline = [None, None];
    if slide {
        let blocks = crate::apxl1_outline::outline(k1, holder);
        for (index, block) in blocks.into_iter().enumerate() {
            if let Some(block) = block.filter(|b| !b.is_empty()) {
                outline[index] = Some(content.text.len());
                content.text.push(block);
            }
        }
    }
    for slot in slots {
        match slot {
            Slot::Layer(layer) => content.order.push(layer),
            Slot::Outline(index) => content.order.extend(outline[index].take().map(Layer::Text)),
        }
    }
    // Outline text whose element is not listed is drawn on top.
    content
        .order
        .extend(outline.into_iter().flatten().map(Layer::Text));
    Ok(content)
}

/// `vertical-alignment` `top`, `middle`, `bottom` as a text layout.
pub(crate) fn layout(alignment: Option<&str>) -> Option<TextLayout> {
    let vertical = match alignment? {
        "top" => VerticalAlign::Top,
        "middle" => VerticalAlign::Middle,
        "bottom" => VerticalAlign::Bottom,
        _ => return None,
    };
    Some(TextLayout {
        vertical,
        ..TextLayout::default()
    })
}

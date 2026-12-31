//! Master slides of Keynote 1 (`master-slide id name`, slides name theirs with
//! `master-slide-id`) and Keynote 2-5 (`master-slide sfa:ID key:name` in every theme,
//! slides reference theirs with `master-ref sfa:IDREF`).

use crate::apxl_drawables::Context;
use crate::apxl_page::{layer_drawables, PageContent};
use crate::xml_tree::Element;
use crate::{KeynoteError, Layer, Master, SlideRef};

/// The master layer slides show (through their `proxy-master-layer`); the
/// `BGMasterSlidePrototypeLayer` holds objects copied onto new slides, not drawn there.
const SHOWN_LAYER: &str = "BGMasterSlideLayer";

/// Masters in document order, each with the identifier slides use to reference it.
pub(crate) struct Masters<'a> {
    pub list: Vec<Master>,
    ids: Vec<Option<&'a str>>,
    elements: Vec<&'a Element>,
}

impl<'a> Masters<'a> {
    pub(crate) fn read(root: &'a Element) -> Self {
        let mut elements = Vec::new();
        root.find_all("master-slide", &mut elements);
        let list = elements
            .iter()
            .enumerate()
            .map(|(index, m)| Master {
                reference: SlideRef::XmlElement(index),
                name: m.attribute("name").map(str::to_owned),
                text: Vec::new(),
                media: Vec::new(),
                shapes: Vec::new(),
                order: Vec::new(),
            })
            .collect();
        let ids = elements
            .iter()
            .map(|m| m.attribute("ID").or_else(|| m.attribute("id")))
            .collect();
        Self { list, ids, elements }
    }

    /// Reads what every master shows on its slides (Keynote 2-5): the objects of its shown
    /// layer, placeholders (prompts the slides fill) left out.
    /// `deck` gives the document's lookups; its slide is replaced by each master.
    pub(crate) fn read_content(&mut self, deck: &Context<'a, '_>) -> Result<(), KeynoteError> {
        for (master, element) in self.list.iter_mut().zip(&self.elements) {
            let context = Context {
                slide: element,
                master: None,
                ids: deck.ids,
                styles: deck.styles,
                relative_groups: deck.relative_groups,
                limits: deck.limits,
            };
            let mut page_content = PageContent::default();
            for drawable in layer_drawables(element, |kind| kind == Some(SHOWN_LAYER)) {
                if !drawable.name.ends_with("-placeholder-ref") {
                    page_content.add(&context, drawable)?;
                }
            }
            master.text = page_content.text;
            master.media = page_content.media;
            master.shapes = page_content.shapes;
            // Masters hold no tables.
            master.order = page_content
                .order
                .into_iter()
                .filter(|l| !matches!(l, Layer::Table(_)))
                .collect();
        }
        Ok(())
    }

    /// Reads what Keynote 1 masters (`drawables` without a `page`) show on their slides:
    /// pictures, shapes, text boxes and tables; title, body and page number are prompts.
    pub(crate) fn read_keynote_1(
        &mut self,
        theme: Option<&'a Element>,
        limits: &crate::Limits,
    ) -> Result<(), KeynoteError> {
        for (master, element) in self.list.iter_mut().zip(&self.elements) {
            if element.child("page").is_some() || element.child("drawables").is_none() {
                continue;
            }
            let k1 = crate::apxl1_slide::Keynote1 {
                theme,
                master: Some(element),
                limits,
            };
            let content = crate::apxl1_slide::page(&k1, element, false)?;
            master.text = content.text;
            master.media = content.media;
            master.shapes = content.shapes;
            master.order = content
                .order
                .into_iter()
                .filter(|l| !matches!(l, Layer::Table(_)))
                .collect();
        }
        Ok(())
    }

    /// The master element at `index`.
    pub(crate) fn element(&self, index: usize) -> Option<&'a Element> {
        self.elements.get(index).copied()
    }

    /// The index of the master `slide` is based on.
    pub(crate) fn of(&self, slide: &Element) -> Option<usize> {
        let id = slide
            .attribute("master-slide-id")
            .or_else(|| slide.child("master-ref")?.attribute("IDREF"))?;
        self.ids.iter().position(|m| *m == Some(id))
    }
}

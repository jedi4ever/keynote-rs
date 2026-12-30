//! Master slides of Keynote 1 (`master-slide id name`, slides name theirs with
//! `master-slide-id`) and Keynote 2-5 (`master-slide sfa:ID key:name` in every theme,
//! slides reference theirs with `master-ref sfa:IDREF`).

use crate::xml_tree::Element;
use crate::{Master, SlideRef};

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

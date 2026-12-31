//! A small element tree built from quick-xml events, for the APXL generations.

use quick_xml::events::Event;
use quick_xml::Reader;

use crate::KeynoteError;

const MAX_DEPTH: usize = 512;

pub(crate) enum Node {
    Element(Element),
    Text(String),
}

/// An element with its local name (namespace prefix removed) and local attribute names.
pub(crate) struct Element {
    pub name: String,
    attributes: Vec<(String, String)>,
    pub children: Vec<Node>,
}

impl Element {
    pub(crate) fn attribute(&self, local_name: &str) -> Option<&str> {
        self.attributes
            .iter()
            .find(|(name, _)| name == local_name)
            .map(|(_, value)| value.as_str())
    }

    /// Every attribute, `(local name, value)`, in stored order.
    pub(crate) fn attributes(&self) -> &[(String, String)] {
        &self.attributes
    }

    pub(crate) fn elements(&self) -> impl Iterator<Item = &Element> {
        self.children.iter().filter_map(|node| match node {
            Node::Element(element) => Some(element),
            Node::Text(_) => None,
        })
    }

    pub(crate) fn child(&self, name: &str) -> Option<&Element> {
        self.elements().find(|e| e.name == name)
    }

    /// Descendants named `name` in document order, not looking inside a match.
    pub(crate) fn find_all<'a>(&'a self, name: &str, out: &mut Vec<&'a Element>) {
        for element in self.elements() {
            if element.name == name {
                out.push(element);
            } else {
                element.find_all(name, out);
            }
        }
    }

    pub(crate) fn find(&self, name: &str) -> Option<&Element> {
        let mut found = Vec::new();
        self.find_all(name, &mut found);
        found.into_iter().next()
    }

    /// All text below this element.
    pub(crate) fn text(&self) -> String {
        let mut out = String::new();
        for node in &self.children {
            match node {
                Node::Text(text) => out.push_str(text),
                Node::Element(element) => out.push_str(&element.text()),
            }
        }
        out
    }
}

// Used as a `map_err` callback, which hands over the error by value.
#[allow(clippy::needless_pass_by_value)]
fn bad(message: impl ToString) -> KeynoteError {
    KeynoteError::BadXml(message.to_string())
}

fn element(start: &quick_xml::events::BytesStart<'_>) -> Result<Element, KeynoteError> {
    let mut attributes = Vec::new();
    for attribute in start.attributes() {
        let attribute = attribute.map_err(bad)?;
        let value = attribute
            .normalized_value(quick_xml::XmlVersion::Implicit1_0)
            .map_err(bad)?;
        attributes.push((attribute.key.local_name().as_ref().to_owned(), value.into_owned()));
    }
    Ok(Element {
        name: start.local_name().as_ref().to_owned(),
        attributes,
        children: Vec::new(),
    })
}

fn entity(name: &str) -> Option<char> {
    match name {
        "amp" => Some('&'),
        "lt" => Some('<'),
        "gt" => Some('>'),
        "quot" => Some('"'),
        "apos" => Some('\''),
        _ => None,
    }
}

/// Parses a whole document; it must be well-formed and at most 512 elements deep.
pub(crate) fn parse(xml: &[u8]) -> Result<Element, KeynoteError> {
    let mut reader = Reader::from_reader(xml);
    let mut stack = vec![Element {
        name: String::new(),
        attributes: Vec::new(),
        children: Vec::new(),
    }];
    loop {
        let event = reader.read_event().map_err(bad)?;
        let top = stack.last_mut().ok_or_else(|| bad("unbalanced elements"))?;
        match event {
            Event::Start(start) => {
                let opened = element(&start)?;
                stack.push(opened);
                if stack.len() > MAX_DEPTH {
                    return Err(bad("elements nested too deeply"));
                }
            }
            Event::Empty(empty) => top.children.push(Node::Element(element(&empty)?)),
            Event::Text(text) => top.children.push(Node::Text(text.xml10_content().into_owned())),
            Event::CData(data) => top.children.push(Node::Text(data.xml10_content().into_owned())),
            Event::GeneralRef(reference) => {
                let resolved = match reference.resolve_char_ref().map_err(bad)? {
                    Some(c) => Some(c),
                    None => entity(&reference.xml10_content()),
                };
                let c = resolved.ok_or_else(|| bad("unknown entity"))?;
                top.children.push(Node::Text(c.to_string()));
            }
            Event::End(_) => {
                let closed = stack.pop().ok_or_else(|| bad("unbalanced elements"))?;
                stack
                    .last_mut()
                    .ok_or_else(|| bad("unbalanced elements"))?
                    .children
                    .push(Node::Element(closed));
            }
            Event::Eof => break,
            _ => {}
        }
    }
    let mut document = stack
        .pop()
        .filter(|_| stack.is_empty())
        .ok_or_else(|| bad("document ends inside an element"))?;
    match document
        .children
        .iter()
        .position(|n| matches!(n, Node::Element(_)))
    {
        Some(index) => match document.children.swap_remove(index) {
            Node::Element(root) => Ok(root),
            Node::Text(_) => Err(bad("no root element")),
        },
        None => Err(bad("no root element")),
    }
}

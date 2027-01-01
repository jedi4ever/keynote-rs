//! A small, strict XML reader for the tests: elements, attributes, text and the five
//! predefined entities plus character references. It panics on anything not well-formed
//! (mismatched or unclosed tags, unquoted attributes, a stray `&` or `<`), so every test
//! that parses a part also checks that the part is well-formed.

/// One element with its attributes and children.
#[derive(Debug, Clone, Default)]
pub struct Element {
    pub name: String,
    pub attrs: Vec<(String, String)>,
    pub children: Vec<Node>,
}

/// A child of an element.
#[derive(Debug, Clone)]
pub enum Node {
    Element(Element),
    Text(String),
}

impl Element {
    /// The attribute's value.
    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    }

    /// The attribute's value; panics naming the element when it is missing.
    pub fn at(&self, name: &str) -> &str {
        self.attr(name)
            .unwrap_or_else(|| panic!("<{}> has no {name}: {:?}", self.name, self.attrs))
    }

    /// The attribute as an integer.
    pub fn int(&self, name: &str) -> i64 {
        self.at(name)
            .parse()
            .unwrap_or_else(|_| panic!("{name} is not an integer"))
    }

    /// Direct child elements.
    pub fn elements(&self) -> impl Iterator<Item = &Element> {
        self.children.iter().filter_map(|n| match n {
            Node::Element(e) => Some(e),
            Node::Text(_) => None,
        })
    }

    /// The first direct child named `name`.
    pub fn child(&self, name: &str) -> Option<&Element> {
        self.elements().find(|e| e.name == name)
    }

    /// Every element named `name` below this one, depth first, in document order.
    pub fn all(&self, name: &str) -> Vec<&Element> {
        let mut out = Vec::new();
        for e in self.elements() {
            if e.name == name {
                out.push(e);
            }
            out.extend(e.all(name));
        }
        out
    }

    /// The first element named `name` below this one; panics when there is none.
    pub fn find(&self, name: &str) -> &Element {
        self.all(name)
            .into_iter()
            .next()
            .unwrap_or_else(|| panic!("no <{name}> under <{}>", self.name))
    }

    /// Whether any element below is named `name`.
    pub fn has(&self, name: &str) -> bool {
        !self.all(name).is_empty()
    }

    /// The names of the direct children, in order.
    pub fn child_names(&self) -> Vec<&str> {
        self.elements().map(|e| e.name.as_str()).collect()
    }

    /// All text below this element, concatenated.
    pub fn text(&self) -> String {
        let mut out = String::new();
        for n in &self.children {
            match n {
                Node::Text(t) => out.push_str(t),
                Node::Element(e) => out.push_str(&e.text()),
            }
        }
        out
    }
}

pub use super::xml_parse::parse;

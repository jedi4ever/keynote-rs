//! The parser behind [`super::xml`]: strict, small, panicking on bad input.

use super::xml::{Element, Node};

/// Parses a whole document; panics when it is not well-formed.
pub fn parse(doc: &str) -> Element {
    let mut p = Parser {
        s: doc.as_bytes(),
        i: 0,
    };
    p.skip_prolog();
    let root = p.element();
    p.skip_space();
    assert!(p.i == p.s.len(), "content after the root element at byte {}", p.i);
    root
}

struct Parser<'a> {
    s: &'a [u8],
    i: usize,
}

impl Parser<'_> {
    fn rest(&self) -> &[u8] {
        &self.s[self.i..]
    }

    fn skip_space(&mut self) {
        while self.i < self.s.len() && self.s[self.i].is_ascii_whitespace() {
            self.i += 1;
        }
    }

    fn skip_prolog(&mut self) {
        self.skip_space();
        if self.rest().starts_with(b"<?xml") {
            let end = find(self.rest(), b"?>").expect("unclosed XML declaration");
            self.i += end + 2;
        }
        self.skip_space();
    }

    fn name(&mut self) -> String {
        let start = self.i;
        while self.i < self.s.len() && !b" \t\r\n/>=".contains(&self.s[self.i]) {
            self.i += 1;
        }
        assert!(self.i > start, "expected a name at byte {start}");
        String::from_utf8(self.s[start..self.i].to_vec()).expect("UTF-8 name")
    }

    fn element(&mut self) -> Element {
        assert!(
            self.rest().first() == Some(&b'<'),
            "expected '<' at byte {}",
            self.i
        );
        self.i += 1;
        let mut el = Element {
            name: self.name(),
            ..Element::default()
        };
        loop {
            self.skip_space();
            match self.rest() {
                [b'/', b'>', ..] => {
                    self.i += 2;
                    return el;
                }
                [b'>', ..] => {
                    self.i += 1;
                    break;
                }
                _ => {
                    let key = self.name();
                    self.skip_space();
                    assert!(self.rest().first() == Some(&b'='), "attribute {key} without '='");
                    self.i += 1;
                    self.skip_space();
                    let quote = self.s[self.i];
                    assert!(quote == b'"' || quote == b'\'', "attribute {key} not quoted");
                    self.i += 1;
                    let end = self
                        .rest()
                        .iter()
                        .position(|&c| c == quote)
                        .expect("unclosed value");
                    let raw = &self.s[self.i..self.i + end];
                    assert!(!raw.contains(&b'<'), "'<' in attribute {key}");
                    el.attrs.push((key, decode(raw)));
                    self.i += end + 1;
                }
            }
        }
        loop {
            let text_end = self
                .rest()
                .iter()
                .position(|&c| c == b'<')
                .expect("unclosed element");
            if text_end > 0 {
                el.children
                    .push(Node::Text(decode(&self.s[self.i..self.i + text_end])));
                self.i += text_end;
            }
            if self.rest().starts_with(b"</") {
                self.i += 2;
                let name = self.name();
                assert!(name == el.name, "</{name}> closes <{}>", el.name);
                self.skip_space();
                assert!(self.rest().first() == Some(&b'>'), "bad end tag");
                self.i += 1;
                return el;
            }
            el.children.push(Node::Element(self.element()));
        }
    }
}

fn find(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).position(|w| w == needle)
}

/// Text with entities decoded; panics on a stray `&`.
fn decode(raw: &[u8]) -> String {
    let text = std::str::from_utf8(raw).expect("UTF-8 text");
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        let end = rest[at..]
            .find(';')
            .unwrap_or_else(|| panic!("stray '&' in {text:?}"));
        let entity = &rest[at + 1..at + end];
        out.push(match entity {
            "amp" => '&',
            "lt" => '<',
            "gt" => '>',
            "quot" => '"',
            "apos" => '\'',
            e if e.starts_with("#x") => char::from_u32(u32::from_str_radix(&e[2..], 16).unwrap()).unwrap(),
            e if e.starts_with('#') => char::from_u32(e[1..].parse().unwrap()).unwrap(),
            e => panic!("unknown entity &{e};"),
        });
        rest = &rest[at + end + 1..];
    }
    out.push_str(rest);
    out
}

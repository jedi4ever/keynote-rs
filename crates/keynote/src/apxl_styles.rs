//! Keynote 2-5 text styles (facts: `docs/format/apxl.md`, "Text styles"). A style names its
//! parent by `sf:parent-ident`, looked up in the style's stylesheet and then that
//! stylesheet's parents (`sf:parent-ref`): every master has its own stylesheet, so the same
//! ident means different styles in different places.

use std::collections::HashMap;

use crate::xml_tree::Element;
use crate::{Alignment, CharStyle, Color};

const MAX_DEPTH: usize = 32;

/// Style lookups for one document.
pub(crate) struct Styles<'a> {
    by_id: HashMap<&'a str, (&'a Element, Option<&'a Element>)>,
    by_ident: HashMap<(&'a str, &'a str), &'a Element>,
    sheets: HashMap<&'a str, &'a Element>,
}

impl<'a> Styles<'a> {
    pub(crate) fn build(root: &'a Element) -> Self {
        let mut styles = Self {
            by_id: HashMap::new(),
            by_ident: HashMap::new(),
            sheets: HashMap::new(),
        };
        styles.visit(root, None, 0);
        styles
    }

    fn visit(&mut self, element: &'a Element, sheet: Option<&'a Element>, depth: usize) {
        let sheet = if element.name == "stylesheet" {
            if let Some(id) = element.attribute("ID") {
                self.sheets.insert(id, element);
            }
            Some(element)
        } else {
            sheet
        };
        if element.name.ends_with("style") {
            if let Some(id) = element.attribute("ID") {
                self.by_id.entry(id).or_insert((element, sheet));
            }
            if let (Some(ident), Some(sheet_id)) =
                (element.attribute("ident"), sheet.and_then(|s| s.attribute("ID")))
            {
                self.by_ident.entry((sheet_id, ident)).or_insert(element);
            }
        }
        if depth < 512 {
            for child in element.elements() {
                self.visit(child, sheet, depth + 1);
            }
        }
    }

    /// `ident` in `sheet` or its parents.
    fn ident(
        &self,
        mut sheet: Option<&'a Element>,
        ident: &str,
    ) -> Option<(&'a Element, Option<&'a Element>)> {
        for _ in 0..MAX_DEPTH {
            let current = sheet?;
            if let Some(style) = current
                .attribute("ID")
                .and_then(|id| self.by_ident.get(&(id, ident)))
            {
                return Some((style, Some(current)));
            }
            sheet = self.parent(current);
        }
        None
    }

    fn parent(&self, sheet: &Element) -> Option<&'a Element> {
        self.sheet(sheet.child("parent-ref")?.attribute("IDREF")?)
    }

    /// A stylesheet by `ID`.
    pub(crate) fn sheet(&self, id: &str) -> Option<&'a Element> {
        self.sheets.get(id).copied()
    }

    /// The style with `id` and its ancestors, nearest first. A style stored outside any
    /// stylesheet resolves its parent in `fallback` (the text storage's stylesheet).
    pub(crate) fn chain(&self, id: Option<&str>, fallback: Option<&'a Element>) -> Vec<&'a Element> {
        let mut out = Vec::new();
        let mut next = id
            .and_then(|id| self.by_id.get(id).copied())
            .map(|(s, sheet)| (s, sheet.or(fallback)));
        while let Some((style, sheet)) = next.filter(|_| out.len() < MAX_DEPTH) {
            out.push(style);
            next = match style.attribute("parent-ident") {
                // A style refining the same-named style of the parent stylesheet.
                Some(ident) if style.attribute("ident") == Some(ident) => {
                    self.ident(sheet.and_then(|s| self.parent(s)), ident)
                }
                Some(ident) => self.ident(sheet, ident),
                None => style
                    .child("parent-ref")
                    .and_then(|r| self.by_id.get(r.attribute("IDREF")?).copied()),
            };
        }
        out
    }
}

/// Property `name` of one style.
enum Property<'e> {
    /// Not in this style: inherit.
    Absent,
    /// An empty element: explicitly unset, inheritance stops.
    Unset,
    /// A value element.
    Value(&'e Element),
}

fn property<'e>(style: &'e Element, name: &str) -> Property<'e> {
    match style.child("property-map").and_then(|map| map.child(name)) {
        None => Property::Absent,
        Some(property) => property
            .elements()
            .next()
            .map_or(Property::Unset, Property::Value),
    }
}

/// The nearest stored value of property `name` in `chain`, read with `read`.
fn lookup<T>(chain: &[&Element], name: &str, read: impl Fn(&Element) -> Option<T>) -> Option<T> {
    for style in chain {
        match property(style, name) {
            Property::Absent => {}
            Property::Unset => return None,
            Property::Value(value) => return read(value),
        }
    }
    None
}

fn number(value: &Element) -> Option<f64> {
    value.attribute("number")?.parse().ok()
}

fn color(value: &Element) -> Option<Color> {
    let channel = |key: &str| value.attribute(key).and_then(|v| v.parse::<f64>().ok());
    let alpha = channel("a").unwrap_or(1.0);
    match channel("w") {
        Some(white) => Some(Color {
            red: white,
            green: white,
            blue: white,
            alpha,
        }),
        None => Some(Color {
            red: channel("r")?,
            green: channel("g")?,
            blue: channel("b")?,
            alpha,
        }),
    }
}

/// The character properties of `chain` (nearest first: span style chain, then paragraph
/// style chain).
pub(crate) fn char_style(chain: &[&Element]) -> CharStyle {
    CharStyle {
        font: lookup(chain, "fontName", |v| v.attribute("string").map(str::to_owned)),
        size: lookup(chain, "fontSize", number),
        bold: lookup(chain, "bold", number).map(|v| v != 0.0),
        italic: lookup(chain, "italic", number).map(|v| v != 0.0),
        color: lookup(chain, "fontColor", color),
    }
}

pub(crate) fn alignment(chain: &[&Element]) -> Option<Alignment> {
    let value = lookup(chain, "alignment", number)?;
    // Stored as small integers.
    #[allow(clippy::cast_possible_truncation)]
    let alignment = match value.round() as i64 {
        0 => Alignment::Left,
        1 => Alignment::Right,
        2 => Alignment::Center,
        3 => Alignment::Justified,
        _ => Alignment::Natural,
    };
    Some(alignment)
}

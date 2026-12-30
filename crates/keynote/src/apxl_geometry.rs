//! Frames in Keynote 1-5 XML (facts: `docs/format/apxl.md`, "Geometry").

use std::collections::HashMap;

use crate::xml_tree::Element;
use crate::{Frame, Size};

const MAX_STYLE_DEPTH: usize = 16;

/// Every element with an `ID` (`sfa:ID`), for resolving `IDREF`s.
pub(crate) struct Ids<'a>(HashMap<&'a str, &'a Element>);

impl<'a> Ids<'a> {
    pub(crate) fn build(root: &'a Element) -> Self {
        let mut map = HashMap::new();
        let mut stack = vec![root];
        while let Some(element) = stack.pop() {
            if let Some(id) = element.attribute("ID") {
                map.entry(id).or_insert(element);
            }
            stack.extend(element.elements());
        }
        Self(map)
    }

    pub(crate) fn get(&self, id: &str) -> Option<&'a Element> {
        self.0.get(id).copied()
    }

    /// The element a `*-ref` child named `name` points to.
    pub(crate) fn follow(&self, element: &Element, name: &str) -> Option<&'a Element> {
        self.get(element.child(name)?.attribute("IDREF")?)
    }
}

fn number(element: &Element, name: &str) -> Option<f64> {
    element.attribute(name)?.parse().ok()
}

/// `sf:geometry` with `sf:size w h` and `sf:position x y`.
pub(crate) fn geometry_frame(geometry: &Element) -> Option<Frame> {
    let size = geometry.child("size")?;
    let position = geometry.child("position")?;
    let size = Size::checked(number(size, "w")?, number(size, "h")?)?;
    Frame::checked(number(position, "x")?, number(position, "y")?, size)
}

/// The element's own `geometry` child, or the one its `geometry-ref` names.
pub(crate) fn own_frame(element: &Element, ids: &Ids<'_>) -> Option<Frame> {
    match element.child("geometry") {
        Some(geometry) => geometry_frame(geometry),
        None => geometry_frame(ids.follow(element, "geometry-ref")?),
    }
}

/// The geometry in the element's placeholder style (`style/placeholder-style-ref`), or in
/// that style's parents (`parent-ref`).
pub(crate) fn style_frame(element: &Element, ids: &Ids<'_>) -> Option<Frame> {
    let mut style = ids.follow(element.child("style")?, "placeholder-style-ref")?;
    for _ in 0..MAX_STYLE_DEPTH {
        if let Some(frame) = first_geometry(style) {
            return Some(frame);
        }
        style = ids.follow(style, "parent-ref")?;
    }
    None
}

/// Keynote 1 `size="w h"` with `location="x y"` (title, body) or the translation of
/// `transformation="a b c d x y"` (text boxes, shapes).
pub(crate) fn attribute_frame(element: &Element) -> Option<Frame> {
    let size = Size::parse_pair(element.attribute("size")?)?;
    let (x, y) = match element.attribute("location") {
        Some(location) => crate::geometry::parse_pair(location)?,
        None => translation(element.attribute("transformation")?)?,
    };
    Frame::checked(x, y, size)
}

/// The `x y` of an affine `a b c d x y`.
fn translation(transformation: &str) -> Option<(f64, f64)> {
    let parts: Vec<f64> = transformation
        .split_whitespace()
        .map(str::parse)
        .collect::<Result<_, _>>()
        .ok()?;
    let [_, _, _, _, x, y] = parts.as_slice() else {
        return None;
    };
    Some((*x, *y))
}

/// The first `geometry` below `element` that has a size and position. In a style's
/// property map, `sf:geometry` is the property and wraps the `sf:geometry` value.
fn first_geometry(element: &Element) -> Option<Frame> {
    element.elements().find_map(|child| {
        let own = (child.name == "geometry")
            .then(|| geometry_frame(child))
            .flatten();
        own.or_else(|| first_geometry(child))
    })
}

//! Keynote 4-5 placeholders that paint (facts: `docs/format/apxl.md`, "Themes and masters"):
//! a title or body placeholder whose placeholder style stores a fill is painted behind its
//! text, at the style's frame.

use crate::apxl_drawables::Context;
use crate::xml_tree::Element;
use crate::{PathOp, Shape};

/// The painted box of the placeholder `drawable` refers to (`title-placeholder-ref`, ...),
/// when it holds text and its style stores a fill.
pub(crate) fn painted(context: &Context<'_, '_>, drawable: &Element) -> Option<Shape> {
    let kind = drawable
        .name
        .strip_suffix("-ref")
        .filter(|k| k.ends_with("-placeholder"))?;
    let target = drawable.attribute("IDREF");
    let placeholder = context
        .slide
        .elements()
        .find(|e| e.name == kind && e.attribute("ID") == target)?;
    if placeholder.find("text-body")?.text().trim().is_empty() {
        return None;
    }
    let fill = crate::apxl_shape_style::paint(context, placeholder).fill?;
    let frame = context.placeholder_frame(kind)?;
    let (left, top) = (frame.x, frame.y);
    let (right, bottom) = (left + frame.width, top + frame.height);
    Some(Shape {
        frame,
        path: vec![
            PathOp::Move(left, top),
            PathOp::Line(right, top),
            PathOp::Line(right, bottom),
            PathOp::Line(left, bottom),
            PathOp::Close,
        ],
        fill: Some(fill),
        stroke: None,
        opacity: None,
        shadow: None,
        reflection: None,
        info: crate::ObjectInfo::default(),
        kind: "rectangle",
    })
}

//! Keynote 2-5 shapes (facts: `docs/format/apxl.md`, "Shapes"): `sf:shape` with
//! `sf:geometry` (`sf:angle` in degrees, `sf:horizontalFlip`, `sf:verticalFlip`), `sf:path`
//! holding `sf:point-path` (`sf:type` right, double, star; `sf:point`, `sf:size`),
//! `sf:scalar-path` (`sf:type` 0 rounded rectangle, 1 polygon; `sf:scalar`, `sf:size`) or
//! `sf:bezier-path` / `sf:editable-bezier-path` (`sf:bezier sfa:path`, SVG-like).

use crate::apxl_drawables::Context;
use crate::apxl_geometry::own_frame;
use crate::iwa_shape_kinds as kinds;
use crate::iwa_shape_turn::{place, Turn};
use crate::xml_tree::Element;
use crate::{Frame, PathOp, Shape};

const MAX_DEPTH: usize = 32;

/// Shapes in a drawable (a shape, or a group holding them), in document order. A group's
/// flip and turn (its `sf:geometry`) apply to its children about the group's centre.
pub(crate) fn collect_shapes(context: &Context<'_, '_>, drawable: &Element, out: &mut Vec<Shape>) {
    walk(context, drawable, out, (0.0, 0.0), &mut Vec::new());
}

fn walk(
    context: &Context<'_, '_>,
    element: &Element,
    out: &mut Vec<Shape>,
    offset: (f64, f64),
    turns: &mut Vec<Option<Turn>>,
) {
    match element.name.as_str() {
        "shape" => out.extend(read(context, element, offset).map(|mut shape| {
            for turn in turns.iter().rev().flatten() {
                shape.path = turn.apply(&shape.path);
            }
            shape
        })),
        "group" if turns.len() < MAX_DEPTH => {
            let frame = own_frame(element, context.ids).map(|g| Frame {
                x: g.x + offset.0,
                y: g.y + offset.1,
                ..g
            });
            let turn = frame.filter(|_| context.relative_groups).and_then(|f| {
                let (horizontal, vertical, degrees) = transform(element.child("geometry"));
                Turn::of_group(&f, horizontal, vertical, degrees)
            });
            let origin = match frame.filter(|_| context.relative_groups) {
                Some(g) => (g.x, g.y),
                None => offset,
            };
            turns.push(turn);
            for child in element.elements() {
                walk(context, child, out, origin, turns);
            }
            turns.pop();
        }
        _ => {}
    }
}

/// `sf:horizontalFlip`, `sf:verticalFlip` and `sf:angle` (degrees) of a geometry.
pub(crate) fn transform(geometry: Option<&Element>) -> (bool, bool, f64) {
    let flag = |key: &str| geometry.and_then(|g| g.attribute(key)) == Some("true");
    let degrees = geometry.and_then(|g| number(g, "angle")).unwrap_or(0.0);
    (flag("horizontalFlip"), flag("verticalFlip"), degrees)
}

fn number(element: &Element, key: &str) -> Option<f64> {
    element.attribute(key).and_then(|v| v.parse().ok())
}

fn pair(element: Option<&Element>, a: &str, b: &str) -> Option<(f64, f64)> {
    let element = element?;
    Some((number(element, a)?, number(element, b)?))
}

/// The path in its own coordinates with the size it is drawn in.
fn natural(source: &Element) -> Option<(Vec<PathOp>, (f64, f64), &'static str)> {
    let size = pair(source.child("size"), "w", "h");
    match source.name.as_str() {
        "point-path" => {
            let (w, h) = size?;
            let (a, b) = pair(source.child("point"), "x", "y").unwrap_or((0.0, 0.0));
            match source.attribute("type")? {
                "right" => Some((kinds::arrow(w, h, a, b), (w, h), "arrow")),
                "double" => Some((kinds::double_arrow(w, h, a, b), (w, h), "double arrow")),
                "star" => Some((kinds::star(w, h, a, b), (w, h), "star")),
                _ => None,
            }
        }
        "scalar-path" => {
            let (w, h) = size?;
            let value = number(source, "scalar").unwrap_or(0.0);
            match source.attribute("type") {
                Some("1") => Some((kinds::regular_polygon(w, h, value), (w, h), "polygon")),
                _ => Some((kinds::rounded_rectangle(w, h, value), (w, h), "rectangle")),
            }
        }
        "callout2-path" => {
            let shape = crate::iwa_shape_callout::Callout {
                size: size?,
                tip: (number(source, "tailPositionX")?, number(source, "tailPositionY")?),
                tail: number(source, "tailSize").unwrap_or(0.0),
                radius: number(source, "cornerRadius").unwrap_or(0.0),
                at_centre: source.attribute("tailAtCenter") == Some("true"),
            };
            Some((crate::iwa_shape_callout::callout(&shape), shape.size, "callout"))
        }
        "bezier-path" | "editable-bezier-path" => {
            let path = parse_path(source.find("bezier")?.attribute("path")?);
            crate::iwa_shape_path::fitted(path, "bezier")
        }
        _ => None,
    }
}

/// `M x y L x y C x1 y1 x2 y2 x y Z` as path steps.
pub(crate) fn parse_path(text: &str) -> Vec<PathOp> {
    let mut tokens = text.split_whitespace().peekable();
    let mut out = Vec::new();
    let numbers = |count: usize,
                   tokens: &mut std::iter::Peekable<std::str::SplitWhitespace<'_>>|
     -> Option<Vec<f64>> { (0..count).map(|_| tokens.next()?.parse().ok()).collect() };
    while let Some(command) = tokens.next() {
        let op = match command {
            "M" => numbers(2, &mut tokens).map(|v| PathOp::Move(v[0], v[1])),
            "L" => numbers(2, &mut tokens).map(|v| PathOp::Line(v[0], v[1])),
            "C" => numbers(6, &mut tokens).map(|v| PathOp::Curve(v[0], v[1], v[2], v[3], v[4], v[5])),
            "Z" => Some(PathOp::Close),
            _ => None,
        };
        match op {
            Some(op) => out.push(op),
            None => break,
        }
    }
    while matches!(out.last(), Some(PathOp::Move(..))) {
        out.pop();
    }
    crate::iwa_shape_path::close_if_back_at_start(&mut out);
    out
}

fn read(context: &Context<'_, '_>, element: &Element, offset: (f64, f64)) -> Option<Shape> {
    let frame = own_frame(element, context.ids)?;
    let frame = Frame {
        x: frame.x + offset.0,
        y: frame.y + offset.1,
        ..frame
    };
    if frame.width <= 0.0 && frame.height <= 0.0 {
        return None;
    }
    let (horizontal, vertical, degrees) = transform(element.child("geometry"));
    let flip = (horizontal, vertical);
    let source = element.child("path").and_then(|p| p.elements().next());
    let (path, size, kind) = source.and_then(natural).unwrap_or_else(|| {
        let (w, h) = (frame.width, frame.height);
        (crate::iwa_shape_path::rectangle(w, h), (w, h), "other")
    });
    let paint = crate::apxl_shape_style::paint(context, element);
    // An unpainted box with text is a text box: nothing to draw. Without text it is a shape
    // that paints nothing (Keynote 6 stores the same object as a shape with no fill).
    if paint.fill.is_none() && paint.stroke.is_none() && has_text(element) {
        return None;
    }
    Some(Shape {
        frame,
        path: place(&path, size, &frame, flip, degrees),
        fill: paint.fill,
        stroke: paint.stroke,
        opacity: crate::apxl_style_props::drawable_opacity(context.styles, element),
        shadow: paint.shadow,
        reflection: paint.reflection,
        info: crate::ObjectInfo {
            locked: crate::apxl_shape_style::locked(element),
            ..crate::ObjectInfo::default()
        },
        kind,
    })
}

/// Whether the shape's own text body (`sf:text` -> `sf:text-body`) holds any text.
fn has_text(element: &Element) -> bool {
    element
        .child("text")
        .and_then(|t| t.find("text-body"))
        .is_some_and(|body| !body.text().trim().is_empty())
}

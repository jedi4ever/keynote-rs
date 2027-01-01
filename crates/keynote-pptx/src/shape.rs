//! Shapes: every path the model has (already placed on the slide: scaled, turned and
//! mirrored), with fill, line, line-end marks, shadow, reflection and opacity.

use keynote::PathOp;
use pptx_writer::{Fill, Geometry, Item, Line, Path, Shape};

use crate::context::Context;
use crate::paint::{fill, line};
use crate::shadow::{reflection, shadow};
use crate::units::{color, emu, opacity, transform};

/// The shape, then its line-end marks as shapes of their own: Keynote's marks are outlines
/// the model places exactly (`Shape::line_end_marks`), which DrawingML's few sized presets
/// cannot match.
pub(crate) fn shape(s: &keynote::Shape, cx: &mut Context) -> Vec<Item> {
    let Some((frame, path)) = local_path(&s.path) else {
        return Vec::new();
    };
    let fade = opacity(s.opacity);
    let mut out = Shape::new(transform(&frame), Geometry::Path(path)).opacity(fade);
    if let Some(f) = &s.fill {
        out.fill = fill(f, frame.width, frame.height, cx);
    }
    out.line = s.stroke.as_ref().map(line);
    out.shadow = s.shadow.as_ref().map(|sh| shadow(sh, cx));
    out.reflection = s.reflection.map(|r| reflection(r, frame.height));
    out.description.clone_from(&s.info.description);
    let mut items = vec![Item::Shape(out)];
    if let Some(stroke) = &s.stroke {
        for (mark, filled) in s.line_end_marks() {
            let Some((frame, path)) = local_path(&mark) else {
                continue;
            };
            let c = color(&stroke.color);
            let mut end = Shape::new(transform(&frame), Geometry::Path(path)).opacity(fade);
            if filled {
                end.fill = Fill::solid(c);
            } else {
                end.line = Some(Line::new(emu(stroke.width), c));
            }
            items.push(Item::Shape(end));
        }
    }
    items
}

/// The path's bounding box (control points included) on the slide, and the path moved
/// into it; `None` for a path without points.
pub(crate) fn local_path(ops: &[PathOp]) -> Option<(keynote::Frame, Path)> {
    let points: Vec<(f64, f64)> = ops
        .iter()
        .flat_map(|op| match *op {
            PathOp::Move(x, y) | PathOp::Line(x, y) => vec![(x, y)],
            PathOp::Curve(ax, ay, bx, by, x, y) => vec![(ax, ay), (bx, by), (x, y)],
            PathOp::Close => Vec::new(),
        })
        .filter(|(x, y)| x.is_finite() && y.is_finite())
        .collect();
    let first = points.first()?;
    let (mut x0, mut y0, mut x1, mut y1) = (first.0, first.1, first.0, first.1);
    for &(x, y) in &points {
        (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
    }
    let mut path = Path::new(x1 - x0, y1 - y0);
    for op in ops {
        path = match *op {
            PathOp::Move(x, y) => path.move_to(x - x0, y - y0),
            PathOp::Line(x, y) => path.line_to(x - x0, y - y0),
            PathOp::Curve(ax, ay, bx, by, x, y) => {
                path.cubic_to(ax - x0, ay - y0, bx - x0, by - y0, x - x0, y - y0)
            }
            PathOp::Close => path.close(),
        };
    }
    Some((
        keynote::Frame {
            x: x0,
            y: y0,
            width: x1 - x0,
            height: y1 - y0,
        },
        path,
    ))
}

#[cfg(test)]
#[path = "shape_tests.rs"]
mod tests;

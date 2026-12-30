//! Keynote 6+ shape paths (facts: `docs/format/keynote-iwa.md`, "Shapes").
//!
//! Shape (2011) field 1 -> 3 is the path source: 1 horizontal flip, 2 vertical flip, then one
//! of 3 point path, 4 scalar path, 5 bezier path `{2: natural size, 3: path}`, 6 callout,
//! 8 editable bezier `{1: {1: node {1 in, 2 point, 3 out, 4 type}}, 2: closed}`. A path is a
//! list of elements `{1: type (1 move, 2 line, 4 curve, 5 close), 2: point...}` in the
//! natural size; it is scaled to the shape's frame.

use iwork_core::protobuf::Message;

use crate::iwa_shape_kinds as kinds;
use crate::{Frame, PathOp};

/// `(x, y)` of a point message `{1: x, 2: y}`.
fn point(message: &Message<'_>) -> Option<(f64, f64)> {
    Some((f64::from(message.float(1)?), f64::from(message.float(2)?)))
}

/// The path in natural coordinates and the natural size, with the source kind name.
pub(crate) fn natural_path(source: &Message<'_>) -> Option<(Vec<PathOp>, (f64, f64), &'static str)> {
    if let Some(bezier) = source.message(5) {
        let size = bezier.message(2).and_then(|s| point(&s))?;
        return Some((elements(&bezier.message(3)?), size, "bezier"));
    }
    let sized = |m: &Message<'_>| m.message(3).and_then(|s| point(&s));
    if let Some(scalar) = source.message(4) {
        let (w, h) = sized(&scalar)?;
        let value = scalar.float(2).map_or(0.0, f64::from);
        return Some(match scalar.varint(1) {
            Some(1) => (kinds::regular_polygon(w, h, value), (w, h), "polygon"),
            _ => (kinds::rounded_rectangle(w, h, value), (w, h), "rectangle"),
        });
    }
    if let Some(parametric) = source.message(3) {
        let (w, h) = sized(&parametric)?;
        let (a, b) = parametric
            .message(2)
            .and_then(|p| point(&p))
            .unwrap_or((0.0, 0.0));
        return match parametric.varint(1) {
            Some(1) => Some((kinds::arrow(w, h, a, b), (w, h), "arrow")),
            Some(10) => Some((kinds::double_arrow(w, h, a, b), (w, h), "double arrow")),
            Some(100) => Some((kinds::star(w, h, a, b), (w, h), "star")),
            _ => None,
        };
    }
    if let Some(editable) = source.message(8) {
        let path = editable_path(&editable);
        let size = bounds(&path).map(|(_, _, w, h)| (w, h))?;
        return Some((path, size, "editable"));
    }
    None
}

fn elements(path: &Message<'_>) -> Vec<PathOp> {
    let mut out = Vec::new();
    for element in path.repeated_messages(1) {
        let points: Vec<(f64, f64)> = element.repeated_messages(2).filter_map(|p| point(&p)).collect();
        match (element.varint(1), points.as_slice()) {
            (Some(1), [(x, y), ..]) => out.push(PathOp::Move(*x, *y)),
            (Some(2), [(x, y), ..]) => out.push(PathOp::Line(*x, *y)),
            (Some(4), [(x1, y1), (x2, y2), (x, y), ..]) => {
                out.push(PathOp::Curve(*x1, *y1, *x2, *y2, *x, *y));
            }
            (Some(5), _) => out.push(PathOp::Close),
            _ => {}
        }
    }
    // A move after the last close starts nothing.
    while matches!(out.last(), Some(PathOp::Move(..))) {
        out.pop();
    }
    out
}

/// Editable bezier: nodes with an incoming control point, the point and an outgoing control
/// point; a segment is a curve from one node's out to the next node's in.
fn editable_path(editable: &Message<'_>) -> Vec<PathOp> {
    let mut out = Vec::new();
    for subpath in editable.repeated_messages(1) {
        let nodes: Vec<[(f64, f64); 3]> = subpath
            .repeated_messages(1)
            .filter_map(|n| {
                Some([
                    point(&n.message(1)?)?,
                    point(&n.message(2)?)?,
                    point(&n.message(3)?)?,
                ])
            })
            .collect();
        let Some(first) = nodes.first() else { continue };
        out.push(PathOp::Move(first[1].0, first[1].1));
        let closed = subpath.varint(2) == Some(1);
        let count = if closed { nodes.len() } else { nodes.len() - 1 };
        for i in 0..count {
            let (a, b) = (nodes[i], nodes[(i + 1) % nodes.len()]);
            if a[2] == a[1] && b[0] == b[1] {
                out.push(PathOp::Line(b[1].0, b[1].1));
            } else {
                out.push(PathOp::Curve(a[2].0, a[2].1, b[0].0, b[0].1, b[1].0, b[1].1));
            }
        }
        if closed {
            out.push(PathOp::Close);
        }
    }
    out
}

/// Left, top, width, height of the end points of `path`.
pub(crate) fn bounds(path: &[PathOp]) -> Option<(f64, f64, f64, f64)> {
    let points = path.iter().filter_map(|op| match *op {
        PathOp::Move(x, y) | PathOp::Line(x, y) | PathOp::Curve(_, _, _, _, x, y) => Some((x, y)),
        PathOp::Close => None,
    });
    let (mut x0, mut y0, mut x1, mut y1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    for (x, y) in points {
        x0 = x0.min(x);
        y0 = y0.min(y);
        x1 = x1.max(x);
        y1 = y1.max(y);
    }
    (x0 <= x1).then_some((x0, y0, x1 - x0, y1 - y0))
}

/// `path` (natural size `size`) scaled into `frame`, flipped as stored, then turned by
/// `degrees` (counter-clockwise on screen) about the frame's centre.
pub(crate) fn place(
    path: &[PathOp],
    size: (f64, f64),
    frame: &Frame,
    flip: (bool, bool),
    degrees: f64,
) -> Vec<PathOp> {
    let sx = if size.0 > 0.0 { frame.width / size.0 } else { 1.0 };
    let sy = if size.1 > 0.0 { frame.height / size.1 } else { 1.0 };
    let (sin, cos) = degrees.to_radians().sin_cos();
    let (cx, cy) = (frame.x + frame.width / 2.0, frame.y + frame.height / 2.0);
    let map = |x: f64, y: f64| {
        let x = if flip.0 { size.0 - x } else { x };
        let y = if flip.1 { size.1 - y } else { y };
        let (dx, dy) = (frame.x + x * sx - cx, frame.y + y * sy - cy);
        (cx + dx * cos + dy * sin, cy - dx * sin + dy * cos)
    };
    path.iter()
        .map(|op| match *op {
            PathOp::Move(x, y) => {
                let (x, y) = map(x, y);
                PathOp::Move(x, y)
            }
            PathOp::Line(x, y) => {
                let (x, y) = map(x, y);
                PathOp::Line(x, y)
            }
            PathOp::Curve(x1, y1, x2, y2, x, y) => {
                let ((x1, y1), (x2, y2), (x, y)) = (map(x1, y1), map(x2, y2), map(x, y));
                PathOp::Curve(x1, y1, x2, y2, x, y)
            }
            PathOp::Close => PathOp::Close,
        })
        .collect()
}

/// A `w` x `h` rectangle in natural coordinates, for path kinds not read yet.
pub(crate) fn rectangle(w: f64, h: f64) -> Vec<PathOp> {
    vec![
        PathOp::Move(0.0, 0.0),
        PathOp::Line(w, 0.0),
        PathOp::Line(w, h),
        PathOp::Line(0.0, h),
        PathOp::Close,
    ]
}

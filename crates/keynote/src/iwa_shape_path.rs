//! Keynote 6+ shape paths (facts: `docs/format/keynote-iwa.md`, "Shapes").
//!
//! Shape (2011) field 1 -> 3 is the path source: 1 horizontal flip, 2 vertical flip, then one
//! of 3 point path, 4 scalar path, 5 bezier path `{2: natural size, 3: path}`, 6 callout,
//! 8 editable bezier `{1: {1: node {1 in, 2 point, 3 out, 4 type}}, 2: closed}`. A path is a
//! list of elements `{1: type (1 move, 2 line, 4 curve, 5 close), 2: point...}` in the
//! natural size; it is scaled to the shape's frame.

use iwork_core::protobuf::Message;

use crate::iwa_shape_kinds as kinds;
use crate::PathOp;

/// `(x, y)` of a point message `{1: x, 2: y}`.
fn point(message: &Message<'_>) -> Option<(f64, f64)> {
    Some((f64::from(message.float(1)?), f64::from(message.float(2)?)))
}

/// The path in natural coordinates and the natural size, with the source kind name.
pub(crate) fn natural_path(source: &Message<'_>) -> Option<(Vec<PathOp>, (f64, f64), &'static str)> {
    if let Some(bezier) = source.message(5) {
        return fitted(elements(&bezier.message(3)?), "bezier");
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
    if let Some(callout) = source.message(6) {
        // `{1: size, 2: tail tip, 3: tail size, 4: corner radius, 5: tail at centre}`.
        let size = callout.message(1).and_then(|s| point(&s))?;
        let shape = crate::iwa_shape_callout::Callout {
            size,
            tip: callout.message(2).and_then(|p| point(&p))?,
            tail: callout.float(3).map_or(0.0, f64::from),
            radius: callout.float(4).map_or(0.0, f64::from),
            at_centre: callout.varint(5) == Some(1),
        };
        return Some((crate::iwa_shape_callout::callout(&shape), size, "callout"));
    }
    if let Some(editable) = source.message(8) {
        return fitted(editable_path(&editable), "editable");
    }
    if let Some(connection) = source.message(7) {
        return fitted(crate::iwa_shape_connection::path(&connection)?, "connection");
    }
    None
}

/// A free-form path moved so its true bounds (curves included) start at 0, 0; those bounds
/// are what Keynote fits to the frame (the stored size can be stale after a resize).
pub(crate) fn fitted(
    path: Vec<PathOp>,
    kind: &'static str,
) -> Option<(Vec<PathOp>, (f64, f64), &'static str)> {
    let (x0, y0, w, h) = crate::iwa_shape_bounds::bounds(&path)?;
    let moved = path
        .into_iter()
        .map(|op| match op {
            PathOp::Move(x, y) => PathOp::Move(x - x0, y - y0),
            PathOp::Line(x, y) => PathOp::Line(x - x0, y - y0),
            PathOp::Curve(ax, ay, bx, by, x, y) => {
                PathOp::Curve(ax - x0, ay - y0, bx - x0, by - y0, x - x0, y - y0)
            }
            PathOp::Close => PathOp::Close,
        })
        .collect();
    Some((moved, (w, h), kind))
}

pub(crate) fn elements(path: &Message<'_>) -> Vec<PathOp> {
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
    close_if_back_at_start(&mut out);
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
            let same = |p: (f64, f64), q: (f64, f64)| (p.0 - q.0).abs() < 1e-6 && (p.1 - q.1).abs() < 1e-6;
            if same(a[2], a[1]) && same(b[0], b[1]) {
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

/// An outline that ends on its starting point is closed (as Keynote draws it).
pub(crate) fn close_if_back_at_start(path: &mut Vec<PathOp>) {
    let start = path.iter().rev().find_map(|op| match *op {
        PathOp::Move(x, y) => Some((x, y)),
        _ => None,
    });
    let end = match path.last() {
        Some(PathOp::Line(x, y) | PathOp::Curve(_, _, _, _, x, y)) => Some((*x, *y)),
        _ => None,
    };
    if let (Some(a), Some(b)) = (start, end) {
        if (a.0 - b.0).abs() < 1e-3 && (a.1 - b.1).abs() < 1e-3 {
            path.push(PathOp::Close);
        }
    }
}

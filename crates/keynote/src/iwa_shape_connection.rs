//! Keynote 6+ connection lines (facts: `docs/format/keynote-iwa.md`, "Shapes").
//!
//! A connection line (type 3009) is laid out as a shape (2011); its path source is field 7:
//! `{1: {2: size, 3: path}, 2: type}`. The path has three points: start, a middle point and
//! end. For type 0 the line is the quadratic curve from start to end that passes through
//! the middle point at its half-way parameter (a straight line when the three are in line);
//! the curve's true bounds are the stored frame.

use iwork_core::protobuf::Message;

use crate::PathOp;

/// The path of connection source `connection` in its own coordinates.
pub(crate) fn path(connection: &Message<'_>) -> Option<Vec<PathOp>> {
    let stored = crate::iwa_shape_path::elements(&connection.message(1)?.message(3)?);
    let curved = connection.varint(2).unwrap_or(0) == 0;
    match (curved, stored.as_slice()) {
        (true, [PathOp::Move(x0, y0), PathOp::Line(mx, my), PathOp::Line(x, y)]) => {
            // The control point that puts the curve's half-way point on the middle point.
            let (cx, cy) = (2.0 * mx - (x0 + x) / 2.0, 2.0 * my - (y0 + y) / 2.0);
            let third = |from: f64, control: f64| from + (control - from) * 2.0 / 3.0;
            Some(vec![
                PathOp::Move(*x0, *y0),
                PathOp::Curve(
                    third(*x0, cx),
                    third(*y0, cy),
                    third(*x, cx),
                    third(*y, cy),
                    *x,
                    *y,
                ),
            ])
        }
        // Other types (corner lines; none seen) are drawn through their stored points.
        _ => Some(stored),
    }
}

//! Keynote 4-5 Instant Alpha (facts: `docs/format/apxl.md`, "Media"): a picture's
//! `sf:alpha-mask-path` is the outline of what stays visible, in the picture's natural size.

use crate::apxl_shape::parse_path;
use crate::xml_tree::Element;
use crate::{Frame, PathOp};

/// The outline of the part of the picture `element` that shows, scaled to `frame`.
pub(crate) fn cutout(element: &Element, frame: Option<Frame>) -> Option<Vec<PathOp>> {
    let path = parse_path(element.find("alpha-mask-path")?.attribute("path")?);
    let frame = frame?;
    let natural = element.child("geometry")?.child("naturalSize")?;
    let side = |name: &str| natural.attribute(name).and_then(|v| v.parse::<f64>().ok());
    let (wide, high) = (side("w")?, side("h")?);
    if path.is_empty() || wide <= 0.0 || high <= 0.0 {
        return None;
    }
    let (sx, sy) = (frame.width / wide, frame.height / high);
    let scaled = path.iter().map(|op| match *op {
        PathOp::Move(x, y) => PathOp::Move(x * sx, y * sy),
        PathOp::Line(x, y) => PathOp::Line(x * sx, y * sy),
        PathOp::Curve(ax, ay, bx, by, x, y) => {
            PathOp::Curve(ax * sx, ay * sy, bx * sx, by * sy, x * sx, y * sy)
        }
        PathOp::Close => PathOp::Close,
    });
    Some(scaled.collect())
}

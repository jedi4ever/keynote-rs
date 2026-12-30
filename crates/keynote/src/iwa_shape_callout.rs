//! Callouts (Keynote 6+ path source 6, Keynote 5 `sf:callout2-path`): a box with rounded
//! corners and a tail out to a tip, in natural coordinates (facts: `docs/format/keynote-iwa.md`,
//! "Callouts"; geometry matched against libetonyek's paths for dir 5-9 `callout-shapes.key`
//! and `shapes.key`).
//!
//! The tail aims from the tip at the box centre (or, when not at the centre, at the nearest
//! point of the box shrunk by the corner radius). Where that line crosses the square box, the
//! tail's base runs the tail size along the box each way (see [`Outline`]).

use crate::iwa_shape_callout_outline::Outline;
use crate::PathOp;

/// A callout as stored, in natural units.
#[derive(Clone, Copy)]
pub(crate) struct Callout {
    pub size: (f64, f64),
    pub tip: (f64, f64),
    pub tail: f64,
    pub radius: f64,
    pub at_centre: bool,
}

/// The callout's outline in natural coordinates. A tail whose tip is in the top half is
/// traced mirrored, from the top right corner clockwise (libetonyek's order; same outline).
pub(crate) fn callout(shape: &Callout) -> Vec<PathOp> {
    let height = shape.size.1;
    if shape.tip.1 >= height / 2.0 {
        return traced(shape);
    }
    let mirrored = Callout {
        tip: (shape.tip.0, height - shape.tip.1),
        ..*shape
    };
    let flip = |y: f64| height - y;
    traced(&mirrored)
        .into_iter()
        .map(|op| match op {
            PathOp::Move(x, y) => PathOp::Move(x, flip(y)),
            PathOp::Line(x, y) => PathOp::Line(x, flip(y)),
            PathOp::Curve(ax, ay, bx, by, x, y) => PathOp::Curve(ax, flip(ay), bx, flip(by), x, flip(y)),
            PathOp::Close => PathOp::Close,
        })
        .collect()
}

/// The outline from the bottom right corner counter-clockwise on screen, with the tail.
fn traced(shape: &Callout) -> Vec<PathOp> {
    let (width, height) = shape.size;
    let radius = shape.radius.clamp(0.0, width.min(height) / 2.0);
    let outline = Outline::new(width, height, radius);
    let total = outline.total();
    let tip = shape.tip;
    let aim = if shape.at_centre {
        (width / 2.0, height / 2.0)
    } else {
        (
            tip.0.clamp(radius, width - radius),
            tip.1.clamp(radius, height - radius),
        )
    };
    let inside = (0.0..=width).contains(&tip.0) && (0.0..=height).contains(&tip.1);
    let start = outline.on_outline(0.0);
    let mut out = vec![PathOp::Move(start.0, start.1)];
    let crossing = if inside { None } else { outline.crossing(tip, aim) };
    let Some(middle) = crossing else {
        outline.trace(0.0, outline.closing_side(), &mut out);
        out.push(PathOp::Close);
        return out;
    };
    let half = shape.tail.abs().min(total / 2.0 - 1e-6);
    let (mut before, mut after) = (middle - half, middle + half);
    if before >= 0.0 && after <= total {
        outline.trace(0.0, before, &mut out);
        let base = outline.on_outline(after);
        out.extend([PathOp::Line(tip.0, tip.1), PathOp::Line(base.0, base.1)]);
        outline.trace(after, outline.closing_side(), &mut out);
    } else {
        // The tail's base runs over the start: start after it instead.
        if before < 0.0 {
            before += total;
            after += total;
        }
        after -= total;
        let base = outline.on_outline(after);
        out[0] = PathOp::Move(base.0, base.1);
        outline.trace(after, before, &mut out);
        out.push(PathOp::Line(tip.0, tip.1));
    }
    out.push(PathOp::Close);
    out
}

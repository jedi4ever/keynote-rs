//! Placing line end marks (arrow heads, dots, ...) at the ends of an open path (facts:
//! `docs/format/keynote-iwa.md`, "Line ends").
//!
//! A mark is stored pointing down (+y) with the line arriving at its end point. Keynote draws
//! it with its tip (the lowest point) on the end of the line, along the line's direction, at
//! 0.75 x the line width per unit: a 2 pt line's 6-unit arrow is 9 pt (dir 8
//! `group_complex.key` preview).

use crate::{LineEnd, PathOp, Shape};

impl LineEnd {
    /// Size of one unit of the mark, in line widths.
    pub const SCALE: f64 = 0.75;

    /// The mark's outline on the slide for a line `width` wide that ends at `tip`, coming
    /// from `from`.
    #[must_use]
    pub fn placed(&self, tip: (f64, f64), from: (f64, f64), width: f64) -> Vec<PathOp> {
        let length = (tip.0 - from.0).hypot(tip.1 - from.1);
        if length < 1e-9 {
            return Vec::new();
        }
        let d = ((tip.0 - from.0) / length, (tip.1 - from.1) / length);
        let lowest = self
            .path
            .iter()
            .filter_map(|op| match *op {
                PathOp::Move(_, y) | PathOp::Line(_, y) | PathOp::Curve(_, _, _, _, _, y) => Some(y),
                PathOp::Close => None,
            })
            .fold(f64::MIN, f64::max);
        let k = Self::SCALE * width;
        let map = |x: f64, y: f64| {
            let (along, across) = ((y - lowest) * k, (x - self.end_point.0) * k);
            (
                tip.0 + along * d.0 - across * d.1,
                tip.1 + along * d.1 + across * d.0,
            )
        };
        self.path
            .iter()
            .map(|op| match *op {
                PathOp::Move(x, y) => {
                    let (x, y) = map(x, y);
                    PathOp::Move(x, y)
                }
                PathOp::Line(x, y) => {
                    let (x, y) = map(x, y);
                    PathOp::Line(x, y)
                }
                PathOp::Curve(ax, ay, bx, by, x, y) => {
                    let ((ax, ay), (bx, by), (x, y)) = (map(ax, ay), map(bx, by), map(x, y));
                    PathOp::Curve(ax, ay, bx, by, x, y)
                }
                PathOp::Close => PathOp::Close,
            })
            .collect()
    }
}

/// Every point of `path` in drawing order, control points included.
fn points(path: &[PathOp]) -> Vec<(f64, f64)> {
    let mut out = Vec::new();
    for op in path {
        match *op {
            PathOp::Move(x, y) | PathOp::Line(x, y) => out.push((x, y)),
            PathOp::Curve(ax, ay, bx, by, x, y) => out.extend([(ax, ay), (bx, by), (x, y)]),
            PathOp::Close => {}
        }
    }
    out
}

/// The first of `points` away from `at`.
fn away(mut points: impl Iterator<Item = (f64, f64)>, at: (f64, f64)) -> Option<(f64, f64)> {
    points.find(|p| (p.0 - at.0).hypot(p.1 - at.1) > 1e-6)
}

impl Shape {
    /// The line end marks of an open path on the slide, with whether each is filled.
    #[must_use]
    pub fn line_end_marks(&self) -> Vec<(Vec<PathOp>, bool)> {
        let Some(stroke) = &self.stroke else {
            return Vec::new();
        };
        if self.path.iter().any(|op| matches!(op, PathOp::Close)) {
            return Vec::new();
        }
        let points = points(&self.path);
        let mut out = Vec::new();
        if let (Some(mark), Some(&start)) = (&stroke.start, points.first()) {
            if let Some(next) = away(points.iter().copied(), start) {
                out.push((mark.placed(start, next, stroke.width), mark.filled));
            }
        }
        if let (Some(mark), Some(&end)) = (&stroke.end, points.last()) {
            if let Some(from) = away(points.iter().rev().copied(), end) {
                out.push((mark.placed(end, from, stroke.width), mark.filled));
            }
        }
        out
    }
}

//! The box of a callout: a rectangle with rounded corners, walked from the start of its
//! bottom right corner counter-clockwise on screen (facts: `docs/format/keynote-iwa.md`,
//! "Callouts"). Distances along it are measured on the square rectangle; points in a corner
//! are moved onto the corner's arc from its centre.

use crate::iwa_shape_kinds::quad;
use crate::PathOp;

/// One corner or side of the outline: its span along the square box and, for a corner, the
/// centre of its arc.
#[derive(Clone, Copy)]
struct Piece {
    start: f64,
    end: f64,
    centre: Option<(f64, f64)>,
}

/// The square box `width` x `height` walked from `(width - radius, height)`.
pub(crate) struct Outline {
    corners: [(f64, f64); 13],
    along: [f64; 13],
    radius: f64,
    pieces: [Piece; 8],
}

fn distance(a: (f64, f64), b: (f64, f64)) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

impl Outline {
    pub(crate) fn new(width: f64, height: f64, radius: f64) -> Self {
        let (w, h, r) = (width, height, radius);
        let corners = [
            (w - r, h),
            (w, h),
            (w, h - r),
            (w, r),
            (w, 0.0),
            (w - r, 0.0),
            (r, 0.0),
            (0.0, 0.0),
            (0.0, r),
            (0.0, h - r),
            (0.0, h),
            (r, h),
            (w - r, h),
        ];
        let mut along = [0.0; 13];
        for index in 1..13 {
            along[index] = along[index - 1] + distance(corners[index - 1], corners[index]);
        }
        let piece = |from: usize, to: usize, centre| Piece {
            start: along[from],
            end: along[to],
            centre,
        };
        let pieces = [
            piece(0, 2, Some((w - r, h - r))),
            piece(2, 3, None),
            piece(3, 5, Some((w - r, r))),
            piece(5, 6, None),
            piece(6, 8, Some((r, r))),
            piece(8, 9, None),
            piece(9, 11, Some((r, h - r))),
            piece(11, 12, None),
        ];
        Self {
            corners,
            along,
            radius,
            pieces,
        }
    }

    /// The length of the square box.
    pub(crate) fn total(&self) -> f64 {
        self.along[12]
    }

    /// Where the closing side (the bottom, back to the start) begins.
    pub(crate) fn closing_side(&self) -> f64 {
        self.along[11]
    }

    /// The point `at` along the square box.
    fn point(&self, at: f64) -> (f64, f64) {
        let index = (0..12).find(|&k| at <= self.along[k + 1]).unwrap_or(11);
        let (from, to) = (self.corners[index], self.corners[index + 1]);
        let length = self.along[index + 1] - self.along[index];
        let t = if length > 0.0 {
            ((at - self.along[index]) / length).clamp(0.0, 1.0)
        } else {
            0.0
        };
        (from.0 + t * (to.0 - from.0), from.1 + t * (to.1 - from.1))
    }

    /// Where the line from `tip` to `aim` first crosses the square box, as a distance along it.
    pub(crate) fn crossing(&self, tip: (f64, f64), aim: (f64, f64)) -> Option<f64> {
        let (ex, ey) = (aim.0 - tip.0, aim.1 - tip.1);
        let mut best: Option<(f64, f64)> = None;
        for index in 0..12 {
            let (from, to) = (self.corners[index], self.corners[index + 1]);
            let (dx, dy) = (to.0 - from.0, to.1 - from.1);
            let den = dx * ey - dy * ex;
            if den.abs() < 1e-12 {
                continue;
            }
            let on_side = ((tip.0 - from.0) * ey - (tip.1 - from.1) * ex) / den;
            let on_line = ((tip.0 - from.0) * dy - (tip.1 - from.1) * dx) / den;
            let hits = (-1e-9..=1.0 + 1e-9).contains(&on_side) && (0.0..=1.0).contains(&on_line);
            if hits && best.is_none_or(|(_, nearest)| on_line < nearest) {
                let length = self.along[index + 1] - self.along[index];
                best = Some((self.along[index] + on_side.clamp(0.0, 1.0) * length, on_line));
            }
        }
        best.map(|(at, _)| at)
    }

    /// The point `at` along the box, on the rounded outline.
    pub(crate) fn on_outline(&self, at: f64) -> (f64, f64) {
        let point = self.point(at);
        let centre = self
            .pieces
            .iter()
            .find(|p| p.start <= at && at <= p.end)
            .and_then(|p| p.centre);
        match centre {
            Some(c) if self.radius > 0.0 && distance(point, c) > 1e-9 => {
                let scale = self.radius / distance(point, c);
                (c.0 + (point.0 - c.0) * scale, c.1 + (point.1 - c.1) * scale)
            }
            _ => point,
        }
    }

    /// The outline from `from` to `to` along the box (the current point is at `from`). A
    /// corner or side of no length is drawn when it lies at or after `from` and before `to`.
    pub(crate) fn trace(&self, from: f64, to: f64, out: &mut Vec<PathOp>) {
        for piece in self.pieces {
            let (low, high) = (piece.start.max(from), piece.end.min(to));
            let empty = (piece.end - piece.start).abs() < 1e-9;
            if !(low < high || empty && from <= piece.start && piece.start < to) {
                continue;
            }
            let end = self.on_outline(high);
            out.push(match piece.centre {
                Some(centre) => {
                    let start = self.on_outline(low);
                    quad(start, arc_control(start, end, centre), end)
                }
                None => PathOp::Line(end.0, end.1),
            });
        }
    }
}

/// Where the tangents at `from` and `to` (on a circle around `centre`) meet.
fn arc_control(from: (f64, f64), to: (f64, f64), centre: (f64, f64)) -> (f64, f64) {
    let radius = distance(from, centre);
    let first = (from.1 - centre.1).atan2(from.0 - centre.0);
    let second = (to.1 - centre.1).atan2(to.0 - centre.0);
    let mut half = (second - first) / 2.0;
    if half.abs() > std::f64::consts::FRAC_PI_2 {
        half -= half.signum() * std::f64::consts::PI;
    }
    let (middle, scale) = (first + half, half.cos());
    if radius < 1e-9 || scale.abs() < 1e-9 {
        return to;
    }
    let reach = radius / scale;
    (centre.0 + reach * middle.cos(), centre.1 + reach * middle.sin())
}

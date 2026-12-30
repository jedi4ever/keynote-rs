//! Keynote 6+ parametric shapes, in natural coordinates (facts: `docs/format/keynote-iwa.md`,
//! "Shapes"; each formula matched against libetonyek's paths in the dir 9 decks).
//!
//! Scalar path (path source 4) `{1: type, 2: scalar, 3: size}`: type 0 rounded rectangle
//! (scalar = corner radius), type 1 regular polygon (scalar = sides). Point path (3)
//! `{1: type, 2: point, 3: size}`: type 1 arrow, 10 double arrow (point = head length, shaft
//! inset as a fraction of the height), 100 star (point = points, inner radius ratio).

use std::f64::consts::PI;

use crate::PathOp;

/// A quadratic curve from `from` via `control` to `to`, as a cubic.
pub(crate) fn quad(from: (f64, f64), control: (f64, f64), to: (f64, f64)) -> PathOp {
    let c1 = (
        from.0 + 2.0 / 3.0 * (control.0 - from.0),
        from.1 + 2.0 / 3.0 * (control.1 - from.1),
    );
    let c2 = (
        to.0 + 2.0 / 3.0 * (control.0 - to.0),
        to.1 + 2.0 / 3.0 * (control.1 - to.1),
    );
    PathOp::Curve(c1.0, c1.1, c2.0, c2.1, to.0, to.1)
}

/// Closed polygon through `points`, consecutive duplicates dropped.
fn polygon(points: &[(f64, f64)]) -> Vec<PathOp> {
    let mut kept: Vec<(f64, f64)> = Vec::new();
    for &p in points {
        if kept
            .last()
            .is_none_or(|q| (q.0 - p.0).abs() > 1e-6 || (q.1 - p.1).abs() > 1e-6)
        {
            kept.push(p);
        }
    }
    while kept.len() > 1 && kept.first() == kept.last() {
        kept.pop();
    }
    let mut out: Vec<PathOp> = kept.iter().map(|&(x, y)| PathOp::Line(x, y)).collect();
    if let Some(PathOp::Line(x, y)) = out.first().copied() {
        out[0] = PathOp::Move(x, y);
        out.push(PathOp::Close);
    }
    out
}

pub(crate) fn rounded_rectangle(w: f64, h: f64, radius: f64) -> Vec<PathOp> {
    let r = radius.clamp(0.0, w.min(h) / 2.0);
    if r <= 0.0 {
        return polygon(&[(w, h), (0.0, h), (0.0, 0.0), (w, 0.0)]);
    }
    vec![
        PathOp::Move(w - r, 0.0),
        quad((w - r, 0.0), (w, 0.0), (w, r)),
        PathOp::Line(w, h - r),
        quad((w, h - r), (w, h), (w - r, h)),
        PathOp::Line(r, h),
        quad((r, h), (0.0, h), (0.0, h - r)),
        PathOp::Line(0.0, r),
        quad((0.0, r), (0.0, 0.0), (r, 0.0)),
        PathOp::Close,
    ]
}

/// Points on the ellipse in `w` x `h` at angle `theta` (0 = top, clockwise), radius `r`.
fn on_ellipse(w: f64, h: f64, theta: f64, r: f64) -> (f64, f64) {
    (
        w / 2.0 + w / 2.0 * r * theta.sin(),
        h / 2.0 - h / 2.0 * r * theta.cos(),
    )
}

pub(crate) fn regular_polygon(w: f64, h: f64, sides: f64) -> Vec<PathOp> {
    let n = sides.round().clamp(3.0, 1000.0);
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss
    )]
    let points: Vec<(f64, f64)> = (0..n as usize)
        .map(|k| on_ellipse(w, h, 2.0 * PI * k as f64 / n, 1.0))
        .collect();
    polygon(&points)
}

pub(crate) fn star(w: f64, h: f64, points: f64, inner: f64) -> Vec<PathOp> {
    let n = points.round().clamp(3.0, 1000.0);
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss
    )]
    let corners: Vec<(f64, f64)> = (0..2 * n as usize)
        .map(|k| on_ellipse(w, h, PI * k as f64 / n, if k % 2 == 0 { 1.0 } else { inner }))
        .collect();
    polygon(&corners)
}

pub(crate) fn arrow(w: f64, h: f64, head: f64, inset: f64) -> Vec<PathOp> {
    let x = w - head.clamp(0.0, w);
    let (top, bottom) = (inset * h, (1.0 - inset) * h);
    polygon(&[
        (0.0, bottom),
        (x, bottom),
        (x, h),
        (w, h / 2.0),
        (x, 0.0),
        (x, top),
        (0.0, top),
    ])
}

pub(crate) fn double_arrow(w: f64, h: f64, head: f64, inset: f64) -> Vec<PathOp> {
    let head = head.clamp(0.0, w / 2.0);
    let (top, bottom) = (inset * h, (1.0 - inset) * h);
    polygon(&[
        (0.0, h / 2.0),
        (head, h),
        (head, bottom),
        (w / 2.0, bottom),
        (w - head, bottom),
        (w - head, h),
        (w, h / 2.0),
        (w - head, 0.0),
        (w - head, top),
        (w / 2.0, top),
        (head, top),
        (head, 0.0),
    ])
}

//! The true bounding box of a path: end points plus the extremes of each cubic curve.

use crate::PathOp;

/// Values of `t` in (0, 1) where one coordinate of the cubic `p0, p1, p2, p3` has an extreme.
fn extremes(p0: f64, p1: f64, p2: f64, p3: f64) -> Vec<f64> {
    // Derivative / 3: a t^2 + b t + c.
    let a = -p0 + 3.0 * p1 - 3.0 * p2 + p3;
    let b = 2.0 * (p0 - 2.0 * p1 + p2);
    let c = p1 - p0;
    let mut roots = Vec::new();
    if a.abs() < 1e-12 {
        if b.abs() > 1e-12 {
            roots.push(-c / b);
        }
    } else {
        let disc = b * b - 4.0 * a * c;
        if disc >= 0.0 {
            let root = disc.sqrt();
            roots.push((-b + root) / (2.0 * a));
            roots.push((-b - root) / (2.0 * a));
        }
    }
    roots.into_iter().filter(|t| *t > 0.0 && *t < 1.0).collect()
}

fn at(p0: f64, p1: f64, p2: f64, p3: f64, t: f64) -> f64 {
    let u = 1.0 - t;
    u * u * u * p0 + 3.0 * u * u * t * p1 + 3.0 * u * t * t * p2 + t * t * t * p3
}

/// Left, top, width, height of everything `path` draws.
pub(crate) fn bounds(path: &[PathOp]) -> Option<(f64, f64, f64, f64)> {
    let mut points: Vec<(f64, f64)> = Vec::new();
    let mut current = (0.0, 0.0);
    for op in path {
        match *op {
            PathOp::Move(x, y) | PathOp::Line(x, y) => {
                points.push((x, y));
                current = (x, y);
            }
            PathOp::Curve(ax, ay, bx, by, x, y) => {
                let (sx, sy) = current;
                for t in extremes(sx, ax, bx, x).into_iter().chain(extremes(sy, ay, by, y)) {
                    points.push((at(sx, ax, bx, x, t), at(sy, ay, by, y, t)));
                }
                points.push((x, y));
                current = (x, y);
            }
            PathOp::Close => {}
        }
    }
    let first = *points.first()?;
    let (mut left, mut top, mut right, mut bottom) = (first.0, first.1, first.0, first.1);
    for (x, y) in points {
        left = left.min(x);
        top = top.min(y);
        right = right.max(x);
        bottom = bottom.max(y);
    }
    Some((left, top, right - left, bottom - top))
}

#[cfg(test)]
mod tests {
    use super::bounds;
    use crate::PathOp;

    #[test]
    fn a_circle_drawn_through_its_diagonal_points_is_bounded_by_its_curve() {
        // Quarter arcs between the 45 degree points of a circle of radius 50 around (50, 50).
        let k = 0.552_284_75 * 50.0;
        let path = [
            PathOp::Move(100.0, 50.0),
            PathOp::Curve(100.0, 50.0 + k, 50.0 + k, 100.0, 50.0, 100.0),
        ];
        let (left, top, width, height) = bounds(&path).unwrap();
        assert!(
            (left - 50.0).abs() < 1e-6 && (top - 50.0).abs() < 1e-6,
            "{left} {top}"
        );
        assert!(
            (width - 50.0).abs() < 1e-6 && (height - 50.0).abs() < 1e-6,
            "{width} {height}"
        );
    }
}

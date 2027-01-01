//! Keynote's Instant Alpha outlines are filled by the even-odd rule; DrawingML consumers
//! (ONLYOFFICE at least) fill sub-paths by the non-zero rule. Turning every sub-path so
//! that its direction alternates with how deeply it is nested makes both rules agree for
//! outlines that do not cross themselves.

use keynote::PathOp;

/// `ops` with sub-paths turned so a hole always runs against the outline around it.
pub(crate) fn even_odd(ops: &[PathOp]) -> Vec<PathOp> {
    let subpaths = split(ops);
    let outlines: Vec<Vec<(f64, f64)>> = subpaths.iter().map(|s| points(s)).collect();
    let mut out = Vec::new();
    for (k, sub) in subpaths.iter().enumerate() {
        let Some(&probe) = outlines[k].first() else {
            continue;
        };
        let depth = outlines
            .iter()
            .enumerate()
            .filter(|(j, o)| *j != k && inside(probe, o))
            .count();
        let clockwise = area(&outlines[k]) > 0.0;
        // Outermost outlines run clockwise (y down), holes against them, islands with them.
        if clockwise == (depth % 2 == 0) {
            out.extend_from_slice(sub);
        } else {
            out.extend(reversed(sub));
        }
    }
    out
}

fn split(ops: &[PathOp]) -> Vec<Vec<PathOp>> {
    let mut subpaths: Vec<Vec<PathOp>> = Vec::new();
    for op in ops {
        if matches!(op, PathOp::Move(..)) || subpaths.is_empty() {
            subpaths.push(Vec::new());
        }
        if let Some(last) = subpaths.last_mut() {
            last.push(*op);
        }
    }
    subpaths
}

/// The outline's corners (curves by their end points).
fn points(sub: &[PathOp]) -> Vec<(f64, f64)> {
    sub.iter()
        .filter_map(|op| match *op {
            PathOp::Move(x, y) | PathOp::Line(x, y) | PathOp::Curve(_, _, _, _, x, y) => Some((x, y)),
            PathOp::Close => None,
        })
        .collect()
}

/// Twice the signed area; positive when the outline runs clockwise with y downwards.
fn area(p: &[(f64, f64)]) -> f64 {
    let n = p.len();
    (0..n)
        .map(|i| p[i].0 * p[(i + 1) % n].1 - p[(i + 1) % n].0 * p[i].1)
        .sum()
}

fn inside(point: (f64, f64), outline: &[(f64, f64)]) -> bool {
    let n = outline.len();
    let mut within = false;
    for i in 0..n {
        let (a, b) = (outline[i], outline[(i + n - 1) % n]);
        if (a.1 > point.1) != (b.1 > point.1) && point.0 < (b.0 - a.0) * (point.1 - a.1) / (b.1 - a.1) + a.0 {
            within = !within;
        }
    }
    within
}

/// The same sub-path run backwards (curves with their control points swapped).
fn reversed(sub: &[PathOp]) -> Vec<PathOp> {
    let closed = sub.iter().any(|op| matches!(op, PathOp::Close));
    let mut ends = Vec::new();
    let mut steps = Vec::new();
    for op in sub {
        match *op {
            PathOp::Move(x, y) => ends.push((x, y)),
            PathOp::Line(x, y) => {
                steps.push(None);
                ends.push((x, y));
            }
            PathOp::Curve(ax, ay, bx, by, x, y) => {
                steps.push(Some((ax, ay, bx, by)));
                ends.push((x, y));
            }
            PathOp::Close => {}
        }
    }
    let Some(&(lx, ly)) = ends.last() else {
        return Vec::new();
    };
    let mut out = vec![PathOp::Move(lx, ly)];
    for (i, step) in steps.iter().enumerate().rev() {
        let (x, y) = ends[i];
        out.push(match *step {
            None => PathOp::Line(x, y),
            Some((ax, ay, bx, by)) => PathOp::Curve(bx, by, ax, ay, x, y),
        });
    }
    if closed {
        out.push(PathOp::Close);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square(x: f64, size: f64, clockwise: bool) -> Vec<PathOp> {
        let corners = [(x, x), (x + size, x), (x + size, x + size), (x, x + size)];
        let mut ops = vec![PathOp::Move(corners[0].0, corners[0].1)];
        let order: Vec<usize> = if clockwise { vec![1, 2, 3] } else { vec![3, 2, 1] };
        ops.extend(order.iter().map(|&i| PathOp::Line(corners[i].0, corners[i].1)));
        ops.push(PathOp::Close);
        ops
    }

    #[test]
    fn a_hole_running_the_same_way_as_its_outline_is_turned() {
        let mut ops = square(0.0, 10.0, true);
        ops.extend(square(3.0, 4.0, true));
        let out = even_odd(&ops);
        let subs = split(&out);
        assert!(area(&points(&subs[0])) > 0.0);
        assert!(area(&points(&subs[1])) < 0.0, "the hole now runs the other way");
        assert_eq!(subs[1].last(), Some(&PathOp::Close));
    }

    #[test]
    fn separate_outlines_all_run_one_way_and_curves_keep_their_shape() {
        let mut ops = square(0.0, 2.0, false);
        ops.extend(square(5.0, 2.0, true));
        let subs = split(&even_odd(&ops));
        assert!(subs.iter().all(|s| area(&points(s)) > 0.0));
        let curve = vec![
            PathOp::Move(0.0, 0.0),
            PathOp::Curve(1.0, 0.0, 2.0, 1.0, 2.0, 2.0),
        ];
        assert_eq!(
            reversed(&curve),
            vec![
                PathOp::Move(2.0, 2.0),
                PathOp::Curve(2.0, 1.0, 1.0, 0.0, 0.0, 0.0)
            ]
        );
    }
}

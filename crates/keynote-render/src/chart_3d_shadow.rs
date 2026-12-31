//! Soft floor shadows under 3D columns (ADR 0033): Keynote 3-5 light the scene from the
//! upper left, so each column casts a blurred grey shadow onto the floor towards the right
//! and back (inferred from Keynote's pictures of dir 5 `charts.key` slides 2 and 4; bars,
//! lines and areas scored worse with it and go without).

use std::fmt::Write;

use crate::chart_3d::{Projector, Solid, P3};
use crate::chart_svg::Svg;

/// How far a point casts its shadow per unit of height (x, z) (inferred).
const CAST: (f64, f64) = (0.45, 0.35);
/// Opacity of the shadow and its blur, in pixels per 100 px of plot (inferred).
const OPACITY: f64 = 0.3;
const BLUR: f64 = 2.0;

/// Draws the floor shadows of `solids` (y up from the floor at 0).
pub(crate) fn shadows(projector: &Projector, solids: &[Solid], size: f64, svg: &mut Svg<'_>) {
    if solids.is_empty() {
        return;
    }
    let blur = (BLUR * size / 100.0).max(0.5);
    let _ = write!(
        svg.defs,
        "<filter id=\"kn-3d-shadow\" x=\"-20%\" y=\"-20%\" width=\"140%\" height=\"140%\"><feGaussianBlur stdDeviation=\"{blur:.2}\"/></filter>"
    );
    let _ = write!(
        svg.body,
        "<g filter=\"url(#kn-3d-shadow)\" fill=\"#000\" fill-opacity=\"{OPACITY}\">"
    );
    for solid in solids {
        let mut points: Vec<(f64, f64)> = Vec::new();
        for face in &solid.faces {
            for &[x, y, z] in &face.points {
                let cast: P3 = [x + y * CAST.0, 0.0, z + y * CAST.1];
                for p in [[x, 0.0, z], cast] {
                    let [sx, sy, _] = projector.point(p);
                    points.push((sx, sy));
                }
            }
        }
        let hull = hull(points);
        let mut list = String::new();
        for (x, y) in &hull {
            let _ = write!(list, "{}{x:.2},{y:.2}", if list.is_empty() { "" } else { " " });
        }
        let _ = write!(svg.body, "<polygon points=\"{list}\"/>");
    }
    svg.body.push_str("</g>");
}

/// The convex hull of `points` (monotone chain).
fn hull(mut points: Vec<(f64, f64)>) -> Vec<(f64, f64)> {
    points.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    points.dedup();
    if points.len() < 3 {
        return points;
    }
    let cross =
        |o: (f64, f64), a: (f64, f64), b: (f64, f64)| (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0);
    let mut out: Vec<(f64, f64)> = Vec::new();
    for pass in 0..2 {
        let start = out.len();
        let iter: Box<dyn Iterator<Item = &(f64, f64)>> = if pass == 0 {
            Box::new(points.iter())
        } else {
            Box::new(points.iter().rev())
        };
        for &p in iter {
            while out.len() >= start + 2 && cross(out[out.len() - 2], out[out.len() - 1], p) <= 0.0 {
                out.pop();
            }
            out.push(p);
        }
        out.pop();
    }
    out
}

//! 3D line and area charts (ADR 0033): each series is a slab one row deep, series 0 in
//! front; a line is a thin ribbon along its values, an area is filled down to its base.
//! Stacked areas share one row, each filled from the series below it.

use keynote::{Chart, ChartKind, ChartView};

use crate::chart_3d::{Face, Solid, P3};
use crate::chart_scale::Scale;
use crate::html_chart_3d::paint;

/// Depth of a row, in category spacings (inferred from Keynote's pictures).
const ROW_DEPTH: f64 = 0.3;
/// Gap between rows per unit of the stored depth gap, in row depths (inferred).
const ROW_GAP: f64 = 0.5;
/// Half the height of a line ribbon, in plot heights (inferred).
const RIBBON: f64 = 0.012;

/// The slabs of a line or area chart in a `w` x `h` plot, and the scene's depth.
pub(crate) fn solids(
    chart: &Chart,
    scale: &Scale,
    view: &ChartView,
    (w, h): (f64, f64),
) -> (Vec<Solid>, f64) {
    let count = chart.categories.len();
    #[allow(clippy::cast_precision_loss)] // small counts
    let x_at = |k: usize| {
        if count > 1 {
            w * k as f64 / (count - 1) as f64
        } else {
            w / 2.0
        }
    };
    #[allow(clippy::cast_precision_loss)]
    let row = w / count.max(2) as f64 * ROW_DEPTH;
    let gap = row * ROW_GAP * view.depth_gap.max(0.0);
    let area = chart.kind == ChartKind::Area;
    let shared = area && chart.stacked;
    let rows = if shared { 1 } else { chart.series.len().max(1) };
    #[allow(clippy::cast_precision_loss)]
    let depth = rows as f64 * row + (rows - 1) as f64 * gap;
    let y = |v: f64| scale.fraction(v) * h;
    let mut base = vec![0.0; count];
    let mut solids = Vec::new();
    for (index, series) in chart.series.iter().enumerate() {
        #[allow(clippy::cast_precision_loss)]
        let z0 = if shared { 0.0 } else { index as f64 * (row + gap) };
        let z = (z0, z0 + row);
        let values: Vec<Option<f64>> = (0..count)
            .map(|k| series.values.get(k).copied().flatten())
            .collect();
        let faces = if area {
            let top: Vec<f64> = values
                .iter()
                .zip(&base)
                .map(|(v, b)| v.unwrap_or(0.0) + if shared { *b } else { 0.0 })
                .collect();
            let bottom: Vec<P3> = (0..count)
                .map(|k| [x_at(k), y(if shared { base[k] } else { 0.0 }), 0.0])
                .collect();
            let upper: Vec<P3> = (0..count).map(|k| [x_at(k), y(top[k]), 0.0]).collect();
            if shared {
                base = top;
            }
            slab(&upper, &bottom, z)
        } else {
            ribbon(&values, &x_at, &y, h * RIBBON, z)
        };
        solids.push(Solid {
            faces,
            paint: paint(chart, index),
        });
    }
    (solids, depth)
}

fn at([x, y, _]: P3, z: f64) -> P3 {
    [x, y, z]
}

/// The upward normal of the edge from `a` to `b` (in x and y).
fn up(a: P3, b: P3) -> P3 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let length = dx.hypot(dy).max(1e-9);
    [-dy / length, dx / length, 0.0]
}

/// A slab between the `upper` and `lower` edges (points at z 0), from depth `z.0` to `z.1`.
fn slab(upper: &[P3], lower: &[P3], (z0, z1): (f64, f64)) -> Vec<Face> {
    let (Some(first), Some(last)) = (upper.first(), upper.last()) else {
        return Vec::new();
    };
    let outline: Vec<P3> = upper.iter().chain(lower.iter().rev()).copied().collect();
    let mut faces = vec![
        Face {
            points: outline.iter().map(|p| at(*p, z1)).collect(),
            normal: [0.0, 0.0, 1.0],
        },
        Face {
            points: outline.iter().map(|p| at(*p, z0)).collect(),
            normal: [0.0, 0.0, -1.0],
        },
    ];
    for pair in upper.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        faces.push(Face {
            points: vec![at(a, z0), at(b, z0), at(b, z1), at(a, z1)],
            normal: up(a, b),
        });
    }
    let end = |top: P3, bottom: P3, normal: P3| Face {
        points: vec![at(bottom, z0), at(top, z0), at(top, z1), at(bottom, z1)],
        normal,
    };
    faces.push(end(*first, lower[0], [-1.0, 0.0, 0.0]));
    faces.push(end(*last, lower[lower.len() - 1], [1.0, 0.0, 0.0]));
    faces
}

/// A line as a thin slab `half` above and below its values; gaps break it.
fn ribbon(
    values: &[Option<f64>],
    x: &dyn Fn(usize) -> f64,
    y: &dyn Fn(f64) -> f64,
    half: f64,
    z: (f64, f64),
) -> Vec<Face> {
    let mut faces = Vec::new();
    let mut run: Vec<P3> = Vec::new();
    let mut flush = |run: &mut Vec<P3>| {
        if run.len() > 1 {
            let upper: Vec<P3> = run.iter().map(|p| [p[0], p[1] + half, 0.0]).collect();
            let lower: Vec<P3> = run.iter().map(|p| [p[0], p[1] - half, 0.0]).collect();
            faces.extend(slab(&upper, &lower, z));
        }
        run.clear();
    };
    for (k, value) in values.iter().enumerate() {
        match value {
            Some(v) => run.push([x(k), y(*v), 0.0]),
            None => flush(&mut run),
        }
    }
    flush(&mut run);
    faces
}

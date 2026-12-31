//! 3D pie charts (ADR 0033): the 2D pie seen from a little above, as Keynote 3-5 draw it —
//! a slightly flattened disc (the stored tilt's cosine) on a thin darker rim showing
//! below the front half.

use std::f64::consts::{FRAC_PI_2, PI, TAU};
use std::fmt::Write;

use keynote::{Chart, Fill};

use crate::chart_3d_paint::shaded;
use crate::chart_scale::number_label;
use crate::chart_svg::{Anchor, Svg};
use crate::html_chart_3d::paint;

/// Thickness of the disc, in radii (inferred from Keynote's pictures).
const THICKNESS: f64 = 0.15;
/// Brightness of the rim.
const RIM: f64 = 0.7;
const LABEL_RADIUS: f64 = 0.7;

pub(crate) fn draw(chart: &Chart, width: f64, height: f64, svg: &mut Svg<'_>) {
    let values: Vec<f64> = chart
        .series
        .iter()
        .map(|s| s.values.first().copied().flatten().map_or(0.0, f64::abs))
        .collect();
    let total: f64 = values.iter().sum();
    if total <= 0.0 {
        return;
    }
    let tilt = chart.view.as_ref().map_or(18.5, |v| v.rotation.0).to_radians();
    let squash = tilt.cos();
    let drop = THICKNESS * tilt.sin();
    // The disc and its rim fill the height: 2 ry + drop r = height.
    let r = (width / 2.0).min(height / (2.0 * squash + drop));
    let (rx, ry, h) = (r, r * squash, r * drop);
    let (cx, cy) = (width / 2.0, (height - h) / 2.0);
    let point = |angle: f64, k: f64, dy: f64| (cx + k * rx * angle.cos(), cy + dy + k * ry * angle.sin());
    let mut wedges = Vec::new();
    let mut angle = -FRAC_PI_2;
    for (index, value) in values.iter().enumerate() {
        let sweep = value / total * TAU;
        wedges.push((index, angle, sweep, *value));
        angle += sweep;
    }
    // Rims: the parts of each wedge's edge between 0 and pi (the front, in SVG angles).
    for &(index, start, sweep, _) in &wedges {
        for turn in [-TAU, 0.0, TAU] {
            let (a, b) = ((start + turn).max(0.0), (start + sweep + turn).min(PI));
            if b - a < 1e-6 {
                continue;
            }
            let (p0, p1) = (point(a, 1.0, 0.0), point(b, 1.0, 0.0));
            let (q1, q0) = (point(b, 1.0, h), point(a, 1.0, h));
            let fill = rim_paint(chart, index, svg);
            let _ = write!(
                svg.body,
                "<path d=\"M{:.2},{:.2} A{rx:.2},{ry:.2} 0 0 1 {:.2},{:.2} L{:.2},{:.2} A{rx:.2},{ry:.2} 0 0 0 {:.2},{:.2} Z\" fill=\"{fill}\"/>",
                p0.0, p0.1, p1.0, p1.1, q1.0, q1.1, q0.0, q0.1
            );
        }
    }
    for &(index, start, sweep, value) in &wedges {
        let fill = svg.paint(paint(chart, index).as_ref());
        if sweep >= TAU - 1e-9 {
            let _ = write!(
                svg.body,
                "<ellipse cx=\"{cx:.2}\" cy=\"{cy:.2}\" rx=\"{rx:.2}\" ry=\"{ry:.2}\" fill=\"{fill}\"/>"
            );
        } else if sweep > 0.0 {
            let (x0, y0) = point(start, 1.0, 0.0);
            let (x1, y1) = point(start + sweep, 1.0, 0.0);
            let large = u8::from(sweep > PI);
            let _ = write!(
                svg.body,
                "<path d=\"M{cx:.2},{cy:.2} L{x0:.2},{y0:.2} A{rx:.2},{ry:.2} 0 {large} 1 {x1:.2},{y1:.2} Z\" fill=\"{fill}\"/>"
            );
        }
        if chart.series[index].value_labels && sweep > 0.0 {
            let (lx, ly) = point(start + sweep / 2.0, LABEL_RADIUS, 0.0);
            let text = if chart.style.pie_percent {
                format!("{}%", (value / total * 100.0).round())
            } else {
                number_label(value)
            };
            svg.label(lx, ly, Anchor::Middle, &chart.style.value_labels, &text);
        }
    }
}

/// The rim's paint: a darker solid colour, or the paint under a black veil.
fn rim_paint(chart: &Chart, index: usize, svg: &mut Svg<'_>) -> String {
    match paint(chart, index) {
        Some(Fill::Color(color)) => crate::html_fill::rgba(&shaded(color, RIM)),
        other => svg.paint(other.as_ref()),
    }
}

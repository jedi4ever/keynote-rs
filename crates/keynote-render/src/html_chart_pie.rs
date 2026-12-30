//! Pie charts: one wedge per series (its first value), clockwise from 12 o'clock, filling
//! the frame (Keynote's thumbnail of dir 5 `charts.key` slide 15).

use std::f64::consts::{FRAC_PI_2, TAU};
use std::fmt::Write;

use keynote::{Chart, Fill};

use crate::chart_scale::number_label;
use crate::chart_svg::{Anchor, Svg};
use crate::html_chart_paint::stroke_attributes;

/// Value labels sit at this fraction of the radius.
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
    let (cx, cy, r) = (width / 2.0, height / 2.0, width.min(height) / 2.0);
    let point = |angle: f64, radius: f64| (cx + radius * angle.cos(), cy + radius * angle.sin());
    let mut angle = -FRAC_PI_2;
    for (series, value) in chart.series.iter().zip(&values) {
        let sweep = value / total * TAU;
        let fill = svg.paint(series.fill.as_ref().or(series.color.map(Fill::Color).as_ref()));
        let stroke = stroke_attributes(series.stroke.as_ref());
        if sweep >= TAU - 1e-9 {
            let _ = write!(
                svg.body,
                "<circle cx=\"{cx:.2}\" cy=\"{cy:.2}\" r=\"{r:.2}\" fill=\"{fill}\"{stroke}/>"
            );
        } else if sweep > 0.0 {
            let (x0, y0) = point(angle, r);
            let (x1, y1) = point(angle + sweep, r);
            let large = u8::from(sweep > std::f64::consts::PI);
            let _ = write!(
                svg.body,
                "<path d=\"M{cx:.2},{cy:.2} L{x0:.2},{y0:.2} A{r:.2},{r:.2} 0 {large} 1 {x1:.2},{y1:.2} Z\" fill=\"{fill}\"{stroke}/>"
            );
        }
        if series.value_labels && sweep > 0.0 {
            let (lx, ly) = point(angle + sweep / 2.0, r * LABEL_RADIUS);
            let text = if chart.style.pie_percent {
                format!("{}%", (value / total * 100.0).round())
            } else {
                number_label(*value)
            };
            svg.label(lx, ly, Anchor::Middle, &chart.style.value_labels, &text);
        }
        angle += sweep;
    }
}

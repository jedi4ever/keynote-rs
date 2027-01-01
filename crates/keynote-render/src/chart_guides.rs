//! Keynote 6+ chart lines and value labels (facts: `docs/format/charts.md`, Keynote 6+):
//! lines between categories, the value axis line, and value labels inside the bars.

use keynote::{Chart, ChartKind, LabelPlace};

use crate::chart_format::format_value;
use crate::chart_plot::{line, Plot};
use crate::chart_svg::{font_size, Anchor, Svg};

/// Lines at the edges of the `count` category slots (vertical for columns, horizontal for
/// bars), and the value axis line (left of columns, below bars).
pub(crate) fn category_lines(chart: &Chart, plot: &Plot, count: usize, svg: &mut Svg<'_>) {
    let style = &chart.style;
    let bar = chart.kind == ChartKind::Bar;
    if let Some(grid) = &style.category_gridlines {
        let (from, to) = if bar {
            (plot.top, plot.bottom)
        } else {
            (plot.left, plot.right)
        };
        #[allow(clippy::cast_precision_loss)] // category counts are small
        let slot = (to - from) / count.max(1) as f64;
        for k in 0..=count {
            #[allow(clippy::cast_precision_loss)]
            let at = from + slot * k as f64;
            if bar {
                line(svg, (plot.left, at), (plot.right, at), Some(grid));
            } else {
                line(svg, (at, plot.top), (at, plot.bottom), Some(grid));
            }
        }
    }
    if bar {
        line(
            svg,
            (plot.left, plot.bottom),
            (plot.right, plot.bottom),
            style.value_axis_line.as_ref(),
        );
    } else {
        line(
            svg,
            (plot.left, plot.top),
            (plot.left, plot.bottom),
            style.value_axis_line.as_ref(),
        );
    }
}

/// The value label of a bar from `from_px` to `to_px` across `x, y, w, h`.
pub(crate) fn bar_label(
    chart: &Chart,
    series: &keynote::ChartSeries,
    value: f64,
    (from_px, to_px): (f64, f64),
    (x, y, w, h): (f64, f64, f64, f64),
    svg: &mut Svg<'_>,
) {
    let horizontal = chart.kind == ChartKind::Bar;
    let text = format_value(value, series.label_format.as_ref());
    if series.label_place == LabelPlace::Outside {
        let (lx, ly) = if horizontal {
            (to_px + 4.0, y + h / 2.0)
        } else {
            (x + w / 2.0, to_px - 4.0)
        };
        let anchor = if horizontal { Anchor::Start } else { Anchor::Middle };
        svg.label(lx, ly, anchor, &chart.style.labels, &text);
        return;
    }
    let style = &chart.style.value_labels;
    let fs = font_size(style);
    // Towards the base of the bar from its end (inside end), or its centre (middle).
    let inward = if to_px < from_px { 1.0 } else { -1.0 };
    let middle = f64::midpoint(from_px, to_px);
    if horizontal {
        let (lx, anchor) = match series.label_place {
            LabelPlace::Middle => (middle, Anchor::Middle),
            _ => (
                to_px + inward * 0.4 * fs,
                if inward < 0.0 { Anchor::End } else { Anchor::Start },
            ),
        };
        svg.label(lx, y + h / 2.0, anchor, style, &text);
    } else {
        let ly = match series.label_place {
            LabelPlace::Middle => middle,
            _ => to_px + inward * 0.75 * fs,
        };
        svg.label(x + w / 2.0, ly, Anchor::Middle, style, &text);
    }
}

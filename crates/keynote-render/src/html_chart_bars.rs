//! Column and bar charts (and the column series of mixed charts): one slot per category,
//! groups separated by the style's gap (percent of a bar's width; Keynote 5's theme: 40).

use std::fmt::Write;

use keynote::{Chart, ChartKind};

use crate::chart_format::format_value;
use crate::chart_plot::Plot;
use crate::chart_svg::{font_size, Anchor, Svg};
use crate::html_chart_paint::stroke_attributes;

/// Group gap when the chart does not store one (Keynote 5 theme value).
const DEFAULT_GROUP_GAP: f64 = 40.0;

/// Centres of the category slots across `from`..`to`.
pub(crate) fn slot_centres(count: usize, from: f64, to: f64) -> Vec<f64> {
    #[allow(clippy::cast_precision_loss)] // category counts are small
    let slot = (to - from) / count.max(1) as f64;
    #[allow(clippy::cast_precision_loss)]
    (0..count).map(|k| from + slot * (k as f64 + 0.5)).collect()
}

/// A column chart (`kind` Column) or a bar chart (Bar), axes and labels included.
pub(crate) fn draw(chart: &Chart, plot: &Plot, svg: &mut Svg<'_>) {
    if chart.kind == ChartKind::Bar {
        plot.horizontal_axis(chart, &plot.scale, svg);
        let fs = font_size(&chart.style.labels);
        let ys = slot_centres(chart.categories.len(), plot.top, plot.bottom);
        for (name, y) in chart.categories.iter().zip(ys) {
            svg.label(plot.left - 0.6 * fs, y, Anchor::End, &chart.style.labels, name);
        }
    } else {
        plot.vertical_axis(chart, svg);
        let xs = slot_centres(chart.categories.len(), plot.left, plot.right);
        plot.category_labels(chart, &xs, svg);
    }
    let all: Vec<usize> = (0..chart.series.len()).collect();
    bars(chart, plot, svg, &all);
}

/// The bars of series `picked`.
pub(crate) fn bars(chart: &Chart, plot: &Plot, svg: &mut Svg<'_>, picked: &[usize]) {
    let horizontal = chart.kind == ChartKind::Bar;
    let (from, to) = if horizontal {
        (plot.top, plot.bottom)
    } else {
        (plot.left, plot.right)
    };
    let count = chart.categories.len().max(1);
    #[allow(clippy::cast_precision_loss)] // small counts
    let slot = (to - from) / count as f64;
    let gap = chart.style.group_gap.unwrap_or(DEFAULT_GROUP_GAP) / 100.0;
    let bar_gap = chart.style.bar_gap.unwrap_or(0.0) / 100.0;
    #[allow(clippy::cast_precision_loss)]
    let lanes = if chart.stacked {
        1.0
    } else {
        picked.len().max(1) as f64
    };
    let width = slot / (lanes + gap + (lanes - 1.0) * bar_gap);
    let value_at = |v: f64, second: bool| {
        if horizontal {
            plot.x(v, &plot.scale)
        } else {
            plot.y(v, second)
        }
    };
    for k in 0..chart.categories.len() {
        #[allow(clippy::cast_precision_loss)]
        let start = from + slot * k as f64 + gap * width / 2.0;
        let (mut below, mut above) = (0.0, 0.0);
        for (lane, &i) in picked.iter().enumerate() {
            let series = &chart.series[i];
            let Some(value) = series.values.get(k).copied().flatten() else {
                continue;
            };
            let base = if value < 0.0 { below } else { above };
            let (low, high) = if chart.stacked {
                (base, base + value)
            } else {
                (0.0, value)
            };
            if chart.stacked {
                *(if value < 0.0 { &mut below } else { &mut above }) = high;
            }
            #[allow(clippy::cast_precision_loss)]
            let offset = if chart.stacked {
                0.0
            } else {
                lane as f64 * width * (1.0 + bar_gap)
            };
            let (from_px, to_px) = (
                value_at(low, series.second_axis),
                value_at(high, series.second_axis),
            );
            let across = start + offset;
            let (x, y, w, h) = if horizontal {
                (from_px.min(to_px), across, (to_px - from_px).abs(), width)
            } else {
                (across, from_px.min(to_px), width, (to_px - from_px).abs())
            };
            let fill = svg.paint(
                series
                    .fill
                    .as_ref()
                    .or(series.color.map(keynote::Fill::Color).as_ref()),
            );
            let _ = write!(
                svg.body,
                "<rect x=\"{x:.2}\" y=\"{y:.2}\" width=\"{w:.2}\" height=\"{h:.2}\" fill=\"{fill}\"{}/>",
                stroke_attributes(series.stroke.as_ref())
            );
            if series.value_labels {
                let style = &chart.style.labels;
                let (lx, ly) = if horizontal {
                    (to_px + 4.0, y + h / 2.0)
                } else {
                    (x + w / 2.0, to_px - 4.0)
                };
                let anchor = if horizontal { Anchor::Start } else { Anchor::Middle };
                svg.label(
                    lx,
                    ly,
                    anchor,
                    style,
                    &format_value(value, series.label_format.as_ref()),
                );
            }
        }
    }
}

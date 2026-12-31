//! Line, area and scatter charts (and the line series of mixed charts). Line and area
//! charts spread their categories from the plot's left edge to its right edge (Keynote's
//! thumbnails of dir 5 `charts.key` slides 9 and 11); later area series lie behind
//! earlier ones unless stacked.

use std::fmt::Write;

use keynote::{Chart, ChartKind, Fill, Stroke};

use crate::chart_format::format_value;
use crate::chart_plot::Plot;
use crate::chart_scale::Scale;
use crate::chart_svg::{Anchor, Svg};
use crate::html_chart_paint::stroke_attributes;

/// Line width when the series stores no line (Keynote 6+ so far).
const DEFAULT_LINE_WIDTH: f64 = 2.0;
/// Radius of scatter points (Keynote 5 theme: symbol size 10).
const POINT_RADIUS: f64 = 5.0;

/// Category positions edge to edge (one category: the middle).
pub(crate) fn edge_positions(count: usize, plot: &Plot) -> Vec<f64> {
    if count <= 1 {
        return vec![f64::midpoint(plot.left, plot.right); count];
    }
    #[allow(clippy::cast_precision_loss)] // small counts
    let step = (plot.right - plot.left) / (count - 1) as f64;
    #[allow(clippy::cast_precision_loss)]
    (0..count).map(|k| plot.left + step * k as f64).collect()
}

fn line_of(series: &keynote::ChartSeries) -> Option<Stroke> {
    series.stroke.clone().or_else(|| {
        series.color.map(|color| Stroke {
            color,
            width: DEFAULT_LINE_WIDTH,
            dashes: Vec::new(),
            round: false,
            start: None,
            end: None,
        })
    })
}

/// A line or area chart, axes and labels included.
pub(crate) fn draw(chart: &Chart, plot: &Plot, svg: &mut Svg<'_>) {
    plot.vertical_axis(chart, svg);
    let xs = edge_positions(chart.categories.len(), plot);
    plot.category_labels(chart, &xs, svg);
    if chart.kind == ChartKind::Area {
        areas(chart, plot, svg, &xs);
    } else {
        for i in 0..chart.series.len() {
            series_line(chart, plot, svg, i, &xs);
        }
    }
}

/// Series `i` as a line through its values at `xs`; empty cells break the line.
pub(crate) fn series_line(chart: &Chart, plot: &Plot, svg: &mut Svg<'_>, i: usize, xs: &[f64]) {
    let series = &chart.series[i];
    let stroke = line_of(series);
    let mut runs: Vec<Vec<(f64, f64)>> = vec![Vec::new()];
    for (value, x) in series.values.iter().zip(xs) {
        match value {
            Some(v) => runs
                .last_mut()
                .into_iter()
                .for_each(|r| r.push((*x, plot.y(*v, series.second_axis)))),
            None => runs.push(Vec::new()),
        }
    }
    for run in runs.iter().filter(|r| !r.is_empty()) {
        let points: Vec<String> = run.iter().map(|(x, y)| format!("{x:.2},{y:.2}")).collect();
        let _ = write!(
            svg.body,
            "<polyline points=\"{}\" fill=\"none\" stroke-linejoin=\"round\"{}/>",
            points.join(" "),
            stroke_attributes(stroke.as_ref())
        );
    }
    for (value, x) in series.values.iter().zip(xs) {
        let Some(v) = value else { continue };
        let y = plot.y(*v, series.second_axis);
        if let Some(symbol) = &series.symbol {
            crate::chart_symbol::on_value(svg, symbol, (*x, y));
        }
        if series.value_labels {
            let text = format_value(*v, series.label_format.as_ref());
            svg.label(*x, y - 10.0, Anchor::Middle, &chart.style.labels, &text);
        }
    }
}

fn areas(chart: &Chart, plot: &Plot, svg: &mut Svg<'_>, xs: &[f64]) {
    let mut floor = vec![0.0; xs.len()];
    let order: Vec<usize> = if chart.stacked {
        (0..chart.series.len()).collect()
    } else {
        (0..chart.series.len()).rev().collect()
    };
    for i in order {
        let series = &chart.series[i];
        let top: Vec<f64> = (0..xs.len())
            .map(|k| floor[k] + series.values.get(k).copied().flatten().unwrap_or(0.0))
            .collect();
        let mut path = String::new();
        for (k, x) in xs.iter().enumerate() {
            let _ = write!(
                path,
                "{}{x:.2},{:.2} ",
                if k == 0 { "M" } else { "L" },
                plot.y(top[k], false)
            );
        }
        for (k, x) in xs.iter().enumerate().rev() {
            let base = if chart.stacked { floor[k] } else { 0.0 };
            let _ = write!(path, "L{x:.2},{:.2} ", plot.y(base, false));
        }
        let fill = svg.paint(series.fill.as_ref().or(series.color.map(Fill::Color).as_ref()));
        let _ = write!(svg.body, "<path d=\"{path}Z\" fill=\"{fill}\"/>");
        if chart.stacked {
            floor = top;
        }
    }
}

/// A scatter chart: x and y value axes, one point per (x, y) pair.
pub(crate) fn scatter(chart: &Chart, plot: &Plot, svg: &mut Svg<'_>) {
    let xs = chart
        .series
        .iter()
        .flat_map(|s| s.x_values.iter().copied().flatten());
    let (low, high) = xs.fold((0.0_f64, 0.0_f64), |(l, h), v| (l.min(v), h.max(v)));
    let x_scale = Scale::fit(low, high, None, None, chart.value_axis.steps);
    plot.vertical_axis(chart, svg);
    plot.horizontal_axis(chart, &x_scale, svg);
    for series in &chart.series {
        let fill = svg.paint(series.fill.as_ref());
        let stroke = stroke_attributes(line_of(series).as_ref());
        for (x, y) in series.x_values.iter().zip(&series.values) {
            if let (Some(x), Some(y), Some(symbol)) = (x, y, &series.symbol) {
                crate::chart_symbol::on_value(svg, symbol, (plot.x(*x, &x_scale), plot.y(*y, false)));
            } else if let (Some(x), Some(y)) = (x, y) {
                let _ = write!(
                    svg.body,
                    "<circle cx=\"{:.2}\" cy=\"{:.2}\" r=\"{POINT_RADIUS}\" fill=\"{fill}\"{stroke}/>",
                    plot.x(*x, &x_scale),
                    plot.y(*y, false)
                );
            }
        }
    }
}

//! A chart as inline SVG in an absolutely positioned box at the chart's frame (ADR 0023).
//! The legend has its own frame, drawn from the same SVG (it may lie outside the box).

use std::fmt::Write;

use keynote::{Chart, ChartKind, Fill, Frame};

use crate::chart_plot::Plot;
use crate::chart_svg::{font_size, text_width, Anchor, Svg};

/// Widest spacing of legend entries, in ems of the legend text (Keynote 5: 320 pt apart
/// at 26 pt; narrower legends share their width evenly).
const LEGEND_PITCH: f64 = 12.3;

pub(crate) fn chart_html(chart: &Chart, url: &dyn Fn(&str) -> String, out: &mut String) {
    let Some(frame) = chart.frame else { return };
    let (width, height) = (frame.width, frame.height);
    let mut svg = Svg {
        body: String::new(),
        defs: String::new(),
        url,
    };
    let mut top = 0.0;
    if let Some(title) = &chart.title {
        let fs = font_size(&chart.style.labels);
        svg.label(width / 2.0, fs * 0.75, Anchor::Middle, &chart.style.labels, title);
        top = fs * 1.5;
    }
    match chart.kind {
        ChartKind::Pie if chart.three_d => {
            crate::html_chart_3d_pie::draw(chart, width, height - top, &mut svg);
        }
        ChartKind::Column | ChartKind::Bar | ChartKind::Line | ChartKind::Area if chart.three_d => {
            crate::html_chart_3d::draw(chart, width, height, top, &mut svg);
        }
        ChartKind::Pie => crate::html_chart_pie::draw(chart, width, height - top, &mut svg),
        ChartKind::Column | ChartKind::Bar => {
            crate::html_chart_bars::draw(chart, &Plot::layout(chart, width, height, top), &mut svg);
        }
        ChartKind::Line | ChartKind::Area => {
            crate::html_chart_lines::draw(chart, &Plot::layout(chart, width, height, top), &mut svg);
        }
        ChartKind::Scatter => {
            crate::html_chart_lines::scatter(chart, &Plot::layout(chart, width, height, top), &mut svg);
        }
        ChartKind::Mixed => mixed(chart, &Plot::layout(chart, width, height, top), &mut svg),
        ChartKind::Other(_) => {}
    }
    if let Some(legend) = chart.legend {
        legend_svg(chart, &legend, &frame, &mut svg);
    }
    let _ = write!(
        out,
        "<div class=\"chart\" style=\"left:{}px;top:{}px;width:{width}px;height:{height}px\">\
<svg width=\"{width}\" height=\"{height}\" viewBox=\"0 0 {width} {height}\"><defs>{}</defs>{}</svg></div>",
        frame.x, frame.y, svg.defs, svg.body
    );
}

/// Columns of a mixed chart in category slots, its lines through the slot centres.
fn mixed(chart: &Chart, plot: &Plot, svg: &mut Svg<'_>) {
    plot.vertical_axis(chart, svg);
    let xs = crate::html_chart_bars::slot_centres(chart.categories.len(), plot.left, plot.right);
    plot.category_labels(chart, &xs, svg);
    let columns: Vec<usize> = (0..chart.series.len())
        .filter(|&i| chart.series_kind(i) == ChartKind::Column)
        .collect();
    crate::html_chart_bars::bars(chart, plot, svg, &columns);
    for i in (0..chart.series.len()).filter(|i| !columns.contains(i)) {
        crate::html_chart_lines::series_line(chart, plot, svg, i, &xs);
    }
}

/// One entry per series, one below the other, the block centred in the frame (Keynote
/// 6+ legends as tall as their entries: w0174's thumbnails).
fn legend_column(chart: &Chart, legend: &Frame, frame: &Frame, svg: &mut Svg<'_>) {
    let em = font_size(&chart.style.legend);
    let widest = chart
        .series
        .iter()
        .map(|s| text_width(&s.name, em))
        .fold(0.0, f64::max);
    let left = legend.x - frame.x + (legend.width - 1.65 * em - widest) / 2.0;
    #[allow(clippy::cast_precision_loss)] // few entries
    let pitch = legend.height / chart.series.len() as f64;
    #[allow(clippy::cast_precision_loss)]
    for (index, series) in chart.series.iter().enumerate() {
        let middle = legend.y - frame.y + pitch * (index as f64 + 0.5);
        entry(chart, index, (left, middle), svg);
        svg.label(
            left + 1.65 * em,
            middle,
            Anchor::Start,
            &chart.style.legend,
            &series.name,
        );
    }
}

/// The swatch (or line and symbol) of series `index`, centred on `middle` at `x`.
fn entry(chart: &Chart, index: usize, (x, middle): (f64, f64), svg: &mut Svg<'_>) {
    let series = &chart.series[index];
    let swatch = 0.85 * font_size(&chart.style.legend);
    let paint = if chart.three_d {
        crate::html_chart_3d::paint(chart, index)
    } else if chart.series_kind(index) == ChartKind::Line {
        series
            .stroke
            .as_ref()
            .map(|s| Fill::Color(s.color))
            .or(series.color.map(Fill::Color))
    } else {
        series.fill.clone().or(series.color.map(Fill::Color))
    };
    let top = middle - swatch / 2.0;
    if !crate::chart_symbol::legend_mark(chart, index, (x, top), swatch, svg) {
        let fill = svg.paint(paint.as_ref());
        let _ = write!(
            svg.body,
            "<rect x=\"{x:.2}\" y=\"{top:.2}\" width=\"{swatch:.2}\" height=\"{swatch:.2}\" fill=\"{fill}\"/>"
        );
    }
}

/// One entry per series: a square swatch and the name, centred in the legend frame.
fn legend_svg(chart: &Chart, legend: &Frame, frame: &Frame, svg: &mut Svg<'_>) {
    let names: Vec<&str> = chart.series.iter().map(|s| s.name.as_str()).collect();
    let Some(last) = names.last() else { return };
    let em = font_size(&chart.style.legend);
    if legend.height >= 2.2 * em && names.len() > 1 {
        return legend_column(chart, legend, frame, svg);
    }
    #[allow(clippy::cast_precision_loss)] // few entries
    let pitch = (legend.width / names.len() as f64).min(LEGEND_PITCH * em);
    #[allow(clippy::cast_precision_loss)]
    let total = pitch * (names.len() - 1) as f64 + 1.65 * em + text_width(last, em);
    let start = legend.x - frame.x + (legend.width - total) / 2.0;
    let middle = legend.y - frame.y + legend.height / 2.0;
    for (index, series) in chart.series.iter().enumerate() {
        #[allow(clippy::cast_precision_loss)]
        let x = start + pitch * index as f64;
        entry(chart, index, (x, middle), svg);
        svg.label(
            x + 1.65 * em,
            middle,
            Anchor::Start,
            &chart.style.legend,
            &series.name,
        );
    }
}

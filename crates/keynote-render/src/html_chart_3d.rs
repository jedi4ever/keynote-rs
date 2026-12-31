//! 3D column, bar, line and area charts (ADR 0033): the plot becomes a box seen from the
//! stored angles, with gridlines on its back wall, value labels beside the back wall and
//! category labels under the front edge; bars and slabs are shaded solids.

use keynote::{Chart, ChartKind, Fill};

use crate::chart_3d::{cuboid, Projector, Solid, P3};
use crate::chart_format::format_value;
use crate::chart_plot::{line, Plot};
use crate::chart_scale::Scale;
use crate::chart_svg::{font_size, text_width, Anchor, Svg};

/// Group gap when the chart does not store one (Keynote 5 theme value).
const DEFAULT_GROUP_GAP: f64 = 40.0;
/// Keynote turns bar charts further about the vertical than the stored angle says: 1.5
/// times, fitted to its pictures of dir 5 `charts.key` slides 6 and 8 (cause unknown).
const BAR_TURN: f64 = 1.5;

/// The paint of series `index` in 3D: its material colour, else its 2D paint.
pub(crate) fn paint(chart: &Chart, index: usize) -> Option<Fill> {
    let series = &chart.series[index];
    let line = || series.stroke.as_ref().map(|s| s.color).or(series.color);
    series
        .material
        .map(Fill::Color)
        .or_else(|| match chart.series_kind(index) {
            ChartKind::Line => line().map(Fill::Color),
            _ => series.fill.clone().or_else(|| series.color.map(Fill::Color)),
        })
}

/// Size of the scene box: width, height and depth.
pub(crate) type Extent = (f64, f64, f64);

pub(crate) fn draw(chart: &Chart, width: f64, height: f64, top: f64, svg: &mut Svg<'_>) {
    let mut view = chart.view.clone().unwrap_or_default();
    if chart.kind == ChartKind::Bar {
        view.rotation.1 *= BAR_TURN;
    }
    let plot = Plot::layout(chart, width, height, top);
    let fs = font_size(&chart.style.labels);
    let horizontal = chart.kind == ChartKind::Bar;
    let ticks = (plot.scale.ticks().into_iter()).map(|t| format_value(t, chart.value_axis.format.as_ref()));
    let tick_width = ticks.map(|l| text_width(&l, fs)).fold(0.0, f64::max);
    let rect = if horizontal {
        let names = chart
            .categories
            .iter()
            .map(|c| text_width(c, fs))
            .fold(0.0, f64::max);
        [
            names + 1.2 * fs,
            top + 1.8 * fs,
            width - tick_width / 2.0,
            height - 0.5 * fs,
        ]
    } else {
        // Keynote keeps the 2D plot's left edge though the value labels move right.
        [
            plot.left,
            top + 0.7 * fs,
            width - tick_width - 1.2 * fs,
            height - 1.9 * fs,
        ]
    };
    let w = (rect[2] - rect[0]).max(1.0);
    let solids_for = |h: f64| match chart.kind {
        ChartKind::Line | ChartKind::Area => {
            crate::html_chart_3d_lines::solids(chart, &plot.scale, &view, (w, h))
        }
        _ => boxes(chart, &plot.scale, (w, h)),
    };
    // The scene is as tall as makes its picture fill the plot at one scale both ways.
    let mut h = (rect[3] - rect[1]).max(1.0);
    let depth = solids_for(h).1;
    h = crate::chart_3d::scene_height(&view, w, depth, h / w).max(h * 0.2);
    let (solids, depth) = solids_for(h);
    let extent = (w, h, depth);
    let mut bounds = Vec::new();
    for x in [0.0, w] {
        for y in [0.0, h] {
            for z in [0.0, depth] {
                bounds.push([x, y, z]);
            }
        }
    }
    let projector = Projector::new(&view, &bounds, rect);
    axes(chart, &plot.scale, &projector, extent, svg);
    if chart.kind == ChartKind::Column {
        crate::chart_3d_shadow::shadows(&projector, &solids, rect[3] - rect[1], svg);
    }
    projector.draw(&solids, svg);
}

/// Columns (or bars) as boxes, one category slot each, as deep as they are wide.
fn boxes(chart: &Chart, scale: &Scale, (w, h): (f64, f64)) -> (Vec<Solid>, f64) {
    let horizontal = chart.kind == ChartKind::Bar;
    let (along, across) = if horizontal { (h, w) } else { (w, h) };
    #[allow(clippy::cast_precision_loss)] // small counts
    let slot = along / chart.categories.len().max(1) as f64;
    let gap = chart.style.group_gap.unwrap_or(DEFAULT_GROUP_GAP) / 100.0;
    let bar_gap = chart.style.bar_gap.unwrap_or(0.0) / 100.0;
    #[allow(clippy::cast_precision_loss)]
    let lanes = if chart.stacked {
        1.0
    } else {
        chart.series.len().max(1) as f64
    };
    let bar = slot / (lanes + gap + (lanes - 1.0) * bar_gap);
    let deep = bar;
    let mut solids = Vec::new();
    for k in 0..chart.categories.len() {
        let (mut below, mut above) = (0.0, 0.0);
        for (lane, series) in chart.series.iter().enumerate() {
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
                lane as f64 * bar * (1.0 + bar_gap)
            };
            #[allow(clippy::cast_precision_loss)]
            let start = slot * k as f64 + gap * bar / 2.0 + offset;
            let (v0, v1) = (scale.fraction(low) * across, scale.fraction(high) * across);
            let (v0, v1) = (v0.min(v1), v0.max(v1));
            let (a, b): (P3, P3) = if horizontal {
                ([v0, h - start - bar, 0.0], [v1, h - start, deep])
            } else {
                ([start, v0, 0.0], [start + bar, v1, deep])
            };
            solids.push(Solid {
                faces: cuboid(a, b),
                paint: paint(chart, lane),
            });
        }
    }
    (solids, deep)
}

/// Gridlines on the back wall, value labels beside it, category labels at the front.
fn axes(chart: &Chart, scale: &Scale, projector: &Projector, (wide, high, deep): Extent, svg: &mut Svg<'_>) {
    let style = &chart.style;
    let fs = font_size(&style.labels);
    let horizontal = chart.kind == ChartKind::Bar;
    let at = |point: P3| {
        let [x, y, _] = projector.point(point);
        (x, y)
    };
    // Bar charts: the value labels stand in one row above the back wall's highest corner.
    let row = at([0.0, high, deep]).1.min(at([wide, high, deep]).1) - 0.8 * fs;
    for tick in scale.ticks() {
        let frac = scale.fraction(tick);
        let text = format_value(tick, chart.value_axis.format.as_ref());
        if horizontal {
            let (from, to) = (at([frac * wide, 0.0, deep]), at([frac * wide, high, deep]));
            line(svg, from, to, style.gridlines.as_ref());
            svg.label(to.0, row, Anchor::Middle, &style.labels, &text);
        } else {
            let (from, to) = (at([0.0, frac * high, deep]), at([wide, frac * high, deep]));
            line(svg, from, to, style.gridlines.as_ref());
            svg.label(to.0 + 0.6 * fs, to.1, Anchor::Start, &style.labels, &text);
        }
    }
    let count = chart.categories.len();
    #[allow(clippy::cast_precision_loss)] // small counts
    let centre = |k: usize, along: f64| match chart.kind {
        ChartKind::Line | ChartKind::Area if count > 1 => along * k as f64 / (count - 1) as f64,
        _ => along / count.max(1) as f64 * (k as f64 + 0.5),
    };
    for (k, name) in chart.categories.iter().enumerate() {
        if horizontal {
            let (x, y) = at([0.0, high - centre(k, high), 0.0]);
            svg.label(x - 0.6 * fs, y, Anchor::End, &style.labels, name);
        } else {
            let (x, y) = at([centre(k, wide), 0.0, 0.0]);
            svg.label(x, y + 1.0 * fs, Anchor::Middle, &style.labels, name);
        }
    }
}

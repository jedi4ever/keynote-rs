//! The plot area of a chart with axes: where it sits in the frame, its value scale(s),
//! gridlines and axis labels. Margins are fitted on Keynote's picture of dir 5
//! `charts.key` slide 1 (24 pt labels: plot top 16 pt below the frame, bottom 40 pt above
//! it, left = widest value label + 20 pt; ADR 0023).

use std::fmt::Write;

use keynote::{Chart, ChartKind};

use crate::chart_format::format_value;
use crate::chart_range::{scale_for, second_scale};
use crate::chart_scale::Scale;
use crate::chart_svg::{font_size, text_width, Anchor, Svg};
use crate::html_chart_paint::stroke_attributes;

pub(crate) struct Plot {
    pub left: f64,
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
    /// The value axis (left, or bottom for bar charts).
    pub scale: Scale,
    /// The second value axis (right), for two-axis charts.
    pub second: Option<Scale>,
}

fn widest(labels: impl Iterator<Item = String>, size: f64) -> f64 {
    labels.map(|l| text_width(&l, size)).fold(0.0, f64::max)
}

impl Plot {
    /// The plot area inside a `width` x `height` frame.
    pub(crate) fn layout(chart: &Chart, width: f64, height: f64, top: f64) -> Self {
        let fs = font_size(&chart.style.labels);
        let two = chart.value_axis.two_axes;
        let scale = scale_for(chart, &|i| !(two && chart.series[i].second_axis));
        let second = two.then(|| second_scale(chart));
        let axis = &chart.value_axis;
        let tick_width = |s: &Scale, f| {
            let hidden = axis.hide_labels;
            widest(
                s.ticks()
                    .into_iter()
                    .filter(|_| !hidden)
                    .map(|t| format_value(t, f)),
                fs,
            )
        };
        let (left, right) = if chart.kind == ChartKind::Bar {
            let categories = widest(chart.categories.iter().cloned(), fs);
            (
                categories + 0.85 * fs,
                width - tick_width(&scale, axis.format.as_ref()) / 2.0,
            )
        } else {
            let right = second.as_ref().map_or(width, |s| {
                width - tick_width(s, axis.second_format.as_ref()) - 0.85 * fs
            });
            (tick_width(&scale, axis.format.as_ref()) + 0.85 * fs, right)
        };
        if chart.frame_is_plot {
            // Keynote 6+: the frame is the plot area; labels sit outside it.
            let right = if second.is_some() { right.min(width) } else { width };
            return Self {
                left: 0.0,
                top,
                right,
                bottom: height,
                scale,
                second,
            };
        }
        Self {
            left,
            top: top + fs * 2.0 / 3.0,
            right: right.max(left + 1.0),
            bottom: (height - fs * 5.0 / 3.0).max(top + fs),
            scale,
            second,
        }
    }

    /// Value `v` on the vertical axis (`second` for the right-hand one).
    pub(crate) fn y(&self, v: f64, second: bool) -> f64 {
        let scale = if second {
            self.second.as_ref().unwrap_or(&self.scale)
        } else {
            &self.scale
        };
        self.bottom - scale.fraction(v) * (self.bottom - self.top)
    }

    /// Value `v` on the horizontal axis (bar charts, scatter x).
    pub(crate) fn x(&self, v: f64, scale: &Scale) -> f64 {
        self.left + scale.fraction(v) * (self.right - self.left)
    }

    /// Gridlines and value labels of a vertical value axis, and the axis line.
    pub(crate) fn vertical_axis(&self, chart: &Chart, svg: &mut Svg<'_>) {
        let style = &chart.style;
        let fs = font_size(&style.labels);
        for tick in self.scale.ticks() {
            let y = self.y(tick, false);
            if let Some(grid) = &style.gridlines {
                line(svg, (self.left, y), (self.right, y), Some(grid));
            }
            if !chart.value_axis.hide_labels {
                let text = format_value(tick, chart.value_axis.format.as_ref());
                svg.label(self.left - 0.95 * fs, y, Anchor::End, &style.labels, &text);
            }
        }
        if let Some(second) = &self.second {
            for tick in second.ticks() {
                let y = self.y(tick, true);
                svg.label(
                    self.right + 0.95 * fs,
                    y,
                    Anchor::Start,
                    &style.labels,
                    &format_value(tick, chart.value_axis.second_format.as_ref()),
                );
            }
        }
        line(
            svg,
            (self.left, self.bottom),
            (self.right, self.bottom),
            style.axis_line.as_ref(),
        );
    }

    /// Gridlines and value labels along the bottom (bar charts, scatter x), and the
    /// category axis line on the left.
    pub(crate) fn horizontal_axis(&self, chart: &Chart, scale: &Scale, svg: &mut Svg<'_>) {
        let style = &chart.style;
        let fs = font_size(&style.labels);
        let format = chart
            .value_axis
            .format
            .as_ref()
            .filter(|_| chart.kind == ChartKind::Bar);
        for tick in scale.ticks() {
            let x = self.x(tick, scale);
            if let Some(grid) = style.gridlines.as_ref().filter(|_| chart.kind == ChartKind::Bar) {
                line(svg, (x, self.top), (x, self.bottom), Some(grid));
            }
            if !(chart.kind == ChartKind::Bar && chart.value_axis.hide_labels) {
                let text = format_value(tick, format);
                svg.text(x, self.bottom + 1.45 * fs, Anchor::Middle, &style.labels, &text);
            }
        }
        if chart.kind == ChartKind::Bar {
            line(
                svg,
                (self.left, self.top),
                (self.left, self.bottom),
                style.axis_line.as_ref(),
            );
        }
    }

    /// Category names under the plot at `xs`.
    pub(crate) fn category_labels(&self, chart: &Chart, xs: &[f64], svg: &mut Svg<'_>) {
        let style = chart
            .style
            .category_labels
            .as_ref()
            .unwrap_or(&chart.style.labels);
        let fs = font_size(style);
        for (name, x) in chart.categories.iter().zip(xs) {
            svg.text(*x, self.bottom + 1.45 * fs, Anchor::Middle, style, name);
        }
    }
}

/// A straight line in `stroke` (nothing without one).
pub(crate) fn line(svg: &mut Svg<'_>, from: (f64, f64), to: (f64, f64), stroke: Option<&keynote::Stroke>) {
    if stroke.is_some() {
        let _ = write!(
            svg.body,
            "<line x1=\"{:.2}\" y1=\"{:.2}\" x2=\"{:.2}\" y2=\"{:.2}\"{}/>",
            from.0,
            from.1,
            to.0,
            to.1,
            stroke_attributes(stroke)
        );
    }
}

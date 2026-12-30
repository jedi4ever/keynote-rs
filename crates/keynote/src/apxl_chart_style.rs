//! Paint of Keynote 2-5 charts (facts: `docs/format/charts.md`): the chart style chain
//! (`chart-style-default` and its refinements) holds axis, gridline and text settings and,
//! as properties `Series_0` ... `Series_5`, the series styles with one fill per chart kind.

use crate::apxl_drawables::Context;
use crate::apxl_shape_style::{fill, stroke};
use crate::apxl_styles::{lookup, number};
use crate::chart::{Chart, ChartKind};
use crate::xml_tree::Element;
use crate::{CharStyle, Fill, Size};

/// Fills chart style, series paint and series kinds into `chart`.
pub(crate) fn apply(context: &Context<'_, '_>, info: &Element, model: &Element, chart: &mut Chart) {
    let styles = context.styles;
    let Some(style) = info
        .child("style")
        .and_then(|s| s.elements().next())
        .map(|s| styles.resolve(s))
    else {
        return;
    };
    let chain = styles.chain(style.attribute("ID"), None);
    let flag = |name: &str| lookup(&chain, name, number).map(|v| v != 0.0);
    let line = |show: &str, name: &str| {
        flag(show)
            .unwrap_or(false)
            .then(|| lookup(&chain, name, |v| stroke(styles.resolve(v))))
            .flatten()
    };
    chart.style.gridlines = line(
        "SFC2DShowValueDirectionGridLinesProperty",
        "SFC2DValueDirectionGridLineStrokeProperty",
    );
    chart.style.axis_line = line("SFC2DShowBottomBorderProperty", "SFC2DBottomBorderStrokeProperty");
    chart.style.group_gap = lookup(&chain, "SFCInterSetGapProperty", number);
    chart.style.bar_gap = lookup(&chain, "SFCInterBarGapProperty", number);
    chart.style.pie_percent = flag("SFCShowPieLabelAsPercentageProperty").unwrap_or(false);
    let text = |name: &str| -> CharStyle {
        let paragraph = lookup(&chain, name, |v| Some(styles.resolve(v)));
        let chain = styles.chain(paragraph.and_then(|p| p.attribute("ID")), None);
        crate::apxl_style_props::char_style(&chain)
    };
    chart.style.labels = text("SFCValueAxisParagraphStyleProperty");
    chart.style.legend = text("SFCLegendParagraphStyleProperty");
    let axis = &mut chart.value_axis;
    axis.min = lookup(&chain, "SFCValueAxisMinimumValueProperty", number);
    axis.max = lookup(&chain, "SFCValueAxisMaximumValueProperty", number);
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // a small stored count
    let steps = lookup(&chain, "SFCValueAxisNumberOfStepsProperty", number)
        .filter(|s| (1.0..=100.0).contains(s))
        .map(|s| s as u32);
    axis.steps = steps;
    series_kinds(model, chart);
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let defined = lookup(&chain, "SFCNumberOfDefinedSeriesStylesProperty", number)
        .filter(|n| (1.0..=1000.0).contains(n))
        .map(|n| n as usize);
    for index in 0..chart.series.len() {
        let slot = defined.map_or(index, |n| index % n);
        let Some(series_style) = lookup(&chain, &format!("Series_{slot}"), |v| Some(styles.resolve(v)))
        else {
            continue;
        };
        let series_chain = styles.chain(series_style.attribute("ID"), None);
        let (fill_name, stroke_name, label_name) = property_names(chart.series_kind(index));
        // Mixed charts keep their own copies: `SFC2DMixedColumnFillProperty`, ...
        let mixed = |name: &str| match chart.kind {
            ChartKind::Mixed => name
                .replacen("SFC2D", "SFC2DMixed", 1)
                .replacen("SFCBar", "SFCMixed", 1),
            _ => name.to_owned(),
        };
        let (fill_name, stroke_name) = (fill_name.map(mixed), stroke_name.map(mixed));
        let label_name = label_name.map(|n| {
            if chart.kind == ChartKind::Mixed {
                "SFCMixedShowValueLabelProperty".to_owned()
            } else {
                n.to_owned()
            }
        });
        let paint = |name: &str| lookup(&series_chain, name, |v| Some(styles.resolve(v)));
        let series = &mut chart.series[index];
        series.fill = fill_name
            .and_then(|n| paint(&n))
            .and_then(|v| sized_fill(context, v));
        series.stroke = stroke_name.and_then(|n| paint(&n)).and_then(stroke);
        series.color = paint("SFC2DLineStrokeProperty").and_then(stroke).map(|s| s.color);
        series.value_labels = label_name
            .and_then(|n| lookup(&series_chain, &n, number))
            .is_some_and(|v| v != 0.0);
        if index == 0 && chart.kind == ChartKind::Pie {
            let label = paint("SFCPieSeriesValueParagraphStyleProperty");
            let chain = styles.chain(label.and_then(|p| p.attribute("ID")), None);
            chart.style.value_labels = crate::apxl_style_props::char_style(&chain);
        }
    }
}

/// Fill, stroke and value-label properties of a series style for a kind of plot.
fn property_names(kind: ChartKind) -> (Option<&'static str>, Option<&'static str>, Option<&'static str>) {
    match kind {
        ChartKind::Column => (
            Some("SFC2DColumnFillProperty"),
            None,
            Some("SFCBarShowValueLabelProperty"),
        ),
        ChartKind::Bar => (
            Some("SFC2DBarFillProperty"),
            None,
            Some("SFCBarShowValueLabelProperty"),
        ),
        ChartKind::Area => (
            Some("SFC2DAreaFillProperty"),
            None,
            Some("SFCAreaShowValueLabelProperty"),
        ),
        ChartKind::Pie => (
            Some("SFC2DPieFillProperty"),
            None,
            Some("SFCPieShowValueLabelProperty"),
        ),
        ChartKind::Line => (
            None,
            Some("SFC2DLineStrokeProperty"),
            Some("SFCLineShowValueLabelProperty"),
        ),
        ChartKind::Scatter => (
            Some("SFC2DScatterDataPointFillProperty"),
            Some("SFC2DScatterDataPointStrokeProperty"),
            None,
        ),
        ChartKind::Mixed | ChartKind::Other(_) => (None, None, None),
    }
}

/// A fill; a picture fill's data may sit below `sf:filtered-image` (as `unfiltered` or
/// `unfiltered-ref`), and a tiled picture takes the stored picture size (`unfiltered/size`).
fn sized_fill(context: &Context<'_, '_>, value: &Element) -> Option<Fill> {
    match fill(context, value)? {
        Fill::Image {
            entry,
            tile,
            scale,
            size,
        } => {
            let picture = value.find("filtered-image");
            let entry = entry.or_else(|| crate::apxl_media::data_path(picture?, context.ids));
            let unfiltered = picture.and_then(|p| {
                p.child("unfiltered")
                    .or_else(|| context.ids.follow(p, "unfiltered-ref"))
            });
            let size = size.or_else(|| {
                let s = unfiltered?.child("size")?;
                Size::checked(s.attribute("w")?.parse().ok()?, s.attribute("h")?.parse().ok()?)
            });
            Some(Fill::Image {
                entry,
                tile,
                scale,
                size,
            })
        }
        other => Some(other),
    }
}

/// Mixed charts: `model-property-bag` -> `SFCChartModelSeriesStorageKey` -> one dictionary
/// per series with `SFC2DMixedChartSeriesTypeProperty` (0 line, 2 column) and
/// `SFC2DPlotSeriesOnYAxisProperty` (2 = second axis).
fn series_kinds(model: &Element, chart: &mut Chart) {
    if chart.kind != ChartKind::Mixed {
        return;
    }
    let Some(storage) = model.child("model-property-bag").and_then(|bag| {
        bag.elements().find(|pair| {
            pair.child("key").and_then(|k| k.attribute("string")) == Some("SFCChartModelSeriesStorageKey")
        })
    }) else {
        return;
    };
    let dictionaries = storage
        .child("value")
        .map(|v| v.elements().collect::<Vec<_>>())
        .unwrap_or_default();
    let two_axes = chart.value_axis.two_axes;
    for (series, dictionary) in chart.series.iter_mut().zip(dictionaries) {
        let entry = |key: &str| {
            dictionary
                .elements()
                .find(|p| p.child("key").and_then(|k| k.attribute("string")) == Some(key))
                .and_then(|p| p.child("value")?.attribute("number")?.parse::<i64>().ok())
        };
        series.kind = match entry("SFC2DMixedChartSeriesTypeProperty") {
            Some(0) => Some(ChartKind::Line),
            Some(2) => Some(ChartKind::Column),
            _ => None,
        };
        series.second_axis = two_axes && entry("SFC2DPlotSeriesOnYAxisProperty") == Some(2);
    }
}

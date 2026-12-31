//! Data point symbols, value label and axis number formats of Keynote 2-5 charts (facts:
//! `docs/format/charts.md`; decision: ADR 0042). Symbols and their paint are series style
//! properties named after the plot (`SFC2DLineDataPointSymbolProperty`, ...).

use crate::apxl_shape_style::stroke;
use crate::apxl_styles::{lookup, number, Styles};
use crate::chart::{Chart, ChartKind, ChartSeries};
use crate::xml_tree::Element;
use crate::{ChartSymbol, Color, Fill, NumberFormat};

/// `format-decimal-places` meaning "automatic".
const AUTOMATIC_DECIMALS: u32 = 65_534;

/// Fill, stroke and value-label properties of a series style for a kind of plot.
pub(crate) fn property_names(
    kind: ChartKind,
) -> (Option<&'static str>, Option<&'static str>, Option<&'static str>) {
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

/// A `sf:number-format` (or a reference to one).
fn number_format(styles: &Styles<'_>, value: &Element) -> Option<NumberFormat> {
    let format = styles.resolve(value);
    if format.name != "number-format" {
        return None;
    }
    let attribute = |name: &str| format.attribute(name);
    Some(NumberFormat {
        kind: attribute("format-type").and_then(|t| t.parse().ok()).unwrap_or(0),
        pattern: attribute("format-string").unwrap_or_default().to_owned(),
        decimals: attribute("format-decimal-places")
            .and_then(|d| d.parse().ok())
            .filter(|d| *d != AUTOMATIC_DECIMALS),
        thousands: attribute("format-show-thousands-separator") == Some("true"),
        currency: attribute("format-currency-code").map(str::to_owned),
    })
}

/// The number formats of the value axes (chart style chain `chain`).
pub(crate) fn axis_formats(styles: &Styles<'_>, chain: &[&Element], chart: &mut Chart) {
    let format = |name: &str| lookup(chain, name, |v| number_format(styles, v));
    chart.value_axis.format = format("SFCValueAxisNumberFormatProperty");
    chart.value_axis.second_format = format("SFCValueAxisY2NumberFormatProperty");
}

/// Symbol properties name the plot: `SFC2D{plot}DataPointSymbolProperty`.
fn symbol_plot(kind: ChartKind, mixed: bool) -> Option<&'static str> {
    match (kind, mixed) {
        (ChartKind::Line, false) => Some("Line"),
        (ChartKind::Area, false) => Some("Area"),
        (ChartKind::Scatter, _) => Some("Scatter"),
        (ChartKind::Line, true) => Some("MixedLine"),
        (ChartKind::Area, true) => Some("MixedArea"),
        _ => None,
    }
}

fn solid(fill: Option<&Fill>) -> Option<Color> {
    match fill? {
        Fill::Color(c) => Some(*c),
        _ => None,
    }
}

/// Symbol and value-label format of one series of plot `kind` from its series style chain.
pub(crate) fn series_marks(
    styles: &Styles<'_>,
    chain: &[&Element],
    (kind, mixed, pie_percent): (ChartKind, bool, bool),
    series: &mut ChartSeries,
) {
    let label = if kind == ChartKind::Pie && pie_percent {
        "SFCSeriesValueLabelPieNumberFormatProperty"
    } else {
        "SFCSeriesValueLabelNumberFormatProperty"
    };
    series.label_format = lookup(chain, label, |v| number_format(styles, v));
    let Some(plot) = symbol_plot(kind, mixed) else {
        return;
    };
    let name = |what: &str| format!("SFC2D{plot}{what}Property");
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // a small stored code
    let code = lookup(chain, &name("DataPointSymbol"), number)
        .filter(|c| (1.0..=1000.0).contains(c))
        .map(|c| c as u32);
    let Some(code) = code else { return };
    let flag = |what: &str| lookup(chain, &name(what), number).is_some_and(|v| v != 0.0);
    let outline = lookup(chain, &name("DataPointStroke"), |v| stroke(styles.resolve(v)));
    let fill = if flag("UseStrokeColorForDataPointFill") {
        lookup(chain, &name("Stroke"), |v| stroke(styles.resolve(v))).map(|s| s.color)
    } else if flag("UseSeriesFillForDataPointFill") {
        solid(series.fill.as_ref())
    } else {
        lookup(chain, &name("DataPointFill"), |v| {
            crate::apxl_style_props::color(styles.resolve(v))
        })
    };
    series.symbol = Some(ChartSymbol {
        code,
        size: lookup(chain, &name("DataPointSymbolSize"), number).filter(|s| *s > 0.0 && *s < 1000.0),
        fill,
        stroke: outline,
    });
}

//! Data point symbols on the values of line and scatter series and in the legend (ADR
//! 0042). Measured on Keynote's own pictures of charts (dirs 2-4 `charts.key`,
//! `imagedDrawable-*.pdf`): line symbol 1 is a ring 20 pt across drawn with the 6 pt data
//! point stroke (a 14 pt circle; line charts store no size), scatter symbol 6 a ring of
//! the stored size 10 with a 2 pt stroke, symbol 7 a plus 6 pt across of 2 pt strokes. In
//! the legend a ring is 0.6 of the swatch across with a stroke of 0.19 of it, a plus 0.7
//! across with 0.15 strokes, and a line series has a line of the swatch's width (0.18 of
//! it thick) behind its symbol.

use std::fmt::Write;

use keynote::{Chart, ChartKind, ChartSymbol};

use crate::chart_svg::Svg;
use crate::css_color::svg as css;

/// Size of line symbols, which store none.
const LINE_SYMBOL_SIZE: f64 = 14.0;
/// A plus is this share of the symbol size across.
const PLUS_SHARE: f64 = 0.6;
/// Legend symbols: size and stroke as shares of the swatch.
const LEGEND_SYMBOL: f64 = 0.6;
const LEGEND_STROKE: f64 = 0.19;
const LEGEND_LINE: f64 = 0.18;
const LEGEND_PLUS: f64 = 0.7;

/// `symbol` centred on (`x`, `y`), `size` across, its outline `width` wide (the stored
/// width when `None`). Codes other than 7 are drawn as circles (1 and 6 are circles in
/// Keynote's pictures; the others have no sample).
pub(crate) fn draw(
    svg: &mut Svg<'_>,
    symbol: &ChartSymbol,
    (x, y): (f64, f64),
    size: f64,
    width: Option<f64>,
) {
    let width = width.or(symbol.stroke.as_ref().map(|s| s.width)).unwrap_or(0.0);
    let colour = symbol.stroke.as_ref().map(|s| css(&s.color));
    let stroke = colour.as_ref().map_or_else(
        || " stroke=\"none\"".to_owned(),
        |c| format!(" stroke=\"{c}\" stroke-width=\"{width}\""),
    );
    if symbol.code == 7 {
        let half = size * PLUS_SHARE / 2.0;
        let _ = write!(
            svg.body,
            "<path class=\"kn-symbol-plus\" d=\"M{:.2},{y:.2}h{:.2}M{x:.2},{:.2}v{:.2}\" fill=\"none\"{stroke}/>",
            x - half,
            2.0 * half,
            y - half,
            2.0 * half
        );
        return;
    }
    let fill = symbol.fill.as_ref().map_or_else(|| "none".to_owned(), css);
    let _ = write!(
        svg.body,
        "<circle cx=\"{x:.2}\" cy=\"{y:.2}\" r=\"{:.2}\" fill=\"{fill}\"{stroke}/>",
        size / 2.0
    );
}

/// `symbol` at a value of a plot: its stored size, else the line symbol size.
pub(crate) fn on_value(svg: &mut Svg<'_>, symbol: &ChartSymbol, at: (f64, f64)) {
    draw(svg, symbol, at, symbol.size.unwrap_or(LINE_SYMBOL_SIZE), None);
}

/// The legend mark of series `index` in a `swatch`-sized square at (`x`, `top`) when it
/// is a line (a line and its symbol) or has a symbol; `false` leaves the square swatch.
pub(crate) fn legend_mark(
    chart: &Chart,
    index: usize,
    (x, top): (f64, f64),
    swatch: f64,
    svg: &mut Svg<'_>,
) -> bool {
    let series = &chart.series[index];
    let line = chart.series_kind(index) == ChartKind::Line && !chart.three_d;
    if !line && series.symbol.is_none() {
        return false;
    }
    let middle = top + swatch / 2.0;
    if line {
        let colour = series.stroke.as_ref().map(|s| s.color).or(series.color);
        if let Some(colour) = colour {
            let _ = write!(
                svg.body,
                "<line class=\"kn-legend-line\" x1=\"{x:.2}\" y1=\"{middle:.2}\" x2=\"{:.2}\" y2=\"{middle:.2}\" stroke=\"{}\" stroke-width=\"{:.2}\"/>",
                x + swatch,
                css(&colour),
                swatch * LEGEND_LINE
            );
        }
    }
    if let Some(symbol) = &series.symbol {
        let at = (x + swatch / 2.0, middle);
        // Keynote's legend plus is 0.7 of the swatch across with 0.15 strokes.
        let (size, width) = if symbol.code == 7 {
            (swatch * LEGEND_PLUS / PLUS_SHARE, swatch * 0.15)
        } else {
            (swatch * LEGEND_SYMBOL, swatch * LEGEND_STROKE)
        };
        draw(svg, symbol, at, size, Some(width));
    }
    true
}

//! What a chart puts on its values besides bars and lines: data point symbols and the
//! number formats of axis and value labels (facts: `docs/format/charts.md`; ADR 0042).

use crate::{Color, Stroke};

/// A data point symbol of a line, area or scatter series.
#[derive(Debug, Clone, PartialEq)]
pub struct ChartSymbol {
    /// The stored symbol code (Keynote 2-5): 1 and 6 circles, 7 a plus; 0 is stored as no
    /// symbol (`None` on the series). Other codes are kept as stored.
    pub code: u32,
    /// Size in points, when stored (scatter charts; line charts store none).
    pub size: Option<f64>,
    /// Fill inside the symbol, when stored.
    pub fill: Option<Color>,
    /// Outline of the symbol (a plus is drawn with it), when stored.
    pub stroke: Option<Stroke>,
}

/// A stored number format (Keynote 2-5 `sf:number-format`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct NumberFormat {
    /// `format-type`: 0 number, 1 currency, 2 percentage (others kept as stored).
    pub kind: u32,
    /// `format-string`: an ICU-style pattern, positive and negative parts split by `;`.
    pub pattern: String,
    /// `format-decimal-places`, unless automatic (stored as 65534).
    pub decimals: Option<u32>,
    /// `format-show-thousands-separator`: group digits in threes.
    pub thousands: bool,
    /// `format-currency-code` (ISO 4217), when stored.
    pub currency: Option<String>,
}

//! The value axis of a chart (facts: `docs/format/charts.md`).

/// Range settings of the value axis; unset values are worked out from the data.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ValueAxis {
    /// How an automatic range is rounded.
    pub auto_range: AutoRange,
    /// The axis labels are hidden.
    pub hide_labels: bool,
    /// Lowest value shown, when set by the user.
    pub min: Option<f64>,
    /// Highest value shown, when set by the user.
    pub max: Option<f64>,
    /// Number of steps between gridlines (Keynote's default theme: 4).
    pub steps: Option<u32>,
    /// The axis title, when shown.
    pub title: Option<String>,
    /// A second value axis on the right (series with `second_axis`).
    pub two_axes: bool,
    /// Number format of the axis labels, when stored.
    pub format: Option<crate::NumberFormat>,
    /// Number format of the second axis' labels, when stored.
    pub second_format: Option<crate::NumberFormat>,
}

/// How an automatic value axis range is rounded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AutoRange {
    /// Each step the smallest of 1, 2, 2.5 or 5 x 10^k that covers the data (Keynote 2-5).
    #[default]
    NiceStep,
    /// The highest value rounded up to two digits, the second one even (Keynote 6+).
    TwoDigits,
}

/// Where a value label sits on a bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LabelPlace {
    /// Just beyond the end of the bar (Keynote 2-5).
    #[default]
    Outside,
    /// Inside the bar, at its end.
    InsideEnd,
    /// In the middle of the bar.
    Middle,
}

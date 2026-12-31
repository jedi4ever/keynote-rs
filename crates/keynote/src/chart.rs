//! Charts: what is plotted (kind, categories, series values) and how it is painted
//! (facts: `docs/format/charts.md`; decision: ADR 0023).

use crate::{CharStyle, Fill, Frame, Stroke};

/// How a chart plots its series.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChartKind {
    /// Vertical bars, one group per category.
    Column,
    /// Horizontal bars, one group per category (first category at the top).
    Bar,
    /// Lines through the values, categories spread edge to edge.
    Line,
    /// Filled areas under the values, categories spread edge to edge.
    Area,
    /// Wedges, one per series (its first value).
    Pie,
    /// Points at (x, y) pairs: each series takes two data columns (or rows).
    Scatter,
    /// Columns, lines and areas together: each series names its own kind.
    Mixed,
    /// A kind code this reader does not know (the stored number).
    Other(u32),
}

/// One chart on a slide.
#[derive(Debug, Clone, PartialEq)]
pub struct Chart {
    /// How the series are plotted.
    pub kind: ChartKind,
    /// Series sit on top of each other (stacked columns, bars and areas).
    pub stacked: bool,
    /// Keynote draws it in 3D (`view` says how); the data are those of the 2D kind.
    pub three_d: bool,
    /// How a 3D chart is viewed and lit; `None` for 2D charts.
    pub view: Option<crate::ChartView>,
    /// Where the chart sits (plot area with its axis labels), when stored.
    pub frame: Option<Frame>,
    /// Where the legend sits, in slide coordinates, when shown.
    pub legend: Option<Frame>,
    /// The chart's title, when shown.
    pub title: Option<String>,
    /// Category names (one per value of a series), in order.
    pub categories: Vec<String>,
    /// The series, in order.
    pub series: Vec<ChartSeries>,
    /// The value axis (and the second one of a two-axis chart).
    pub value_axis: ValueAxis,
    /// Lines and text of the chart.
    pub style: ChartStyle,
}

/// One series: its name, values and paint.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ChartSeries {
    /// The series' name (legend entry).
    pub name: String,
    /// One value per category; `None` for an empty cell. Scatter: the y values.
    pub values: Vec<Option<f64>>,
    /// Scatter only: the x values, paired with `values`.
    pub x_values: Vec<Option<f64>>,
    /// Fill of bars, areas and wedges.
    pub fill: Option<Fill>,
    /// Line of line charts and outline of points.
    pub stroke: Option<Stroke>,
    /// The series' own solid colour (its line colour in the theme), when stored.
    pub color: Option<crate::Color>,
    /// Mixed charts: how this series is drawn (column, line or area).
    pub kind: Option<ChartKind>,
    /// Plotted against the second (right-hand) value axis.
    pub second_axis: bool,
    /// Value labels are shown on the bars, points or wedges.
    pub value_labels: bool,
    /// The symbol on each value (line, area and scatter series), when shown.
    pub symbol: Option<crate::ChartSymbol>,
    /// Number format of the value labels (pie charts: of the shares when in percent).
    pub label_format: Option<crate::NumberFormat>,
    /// 3D charts: the colour of the series' material (its texture picture's mean colour
    /// times the diffuse colour), when the picture is known.
    pub material: Option<crate::Color>,
}

/// Range settings of the value axis; unset values are worked out from the data.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ValueAxis {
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

/// Lines, gaps and text of a chart.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ChartStyle {
    /// Gridlines across the value axis, when shown.
    pub gridlines: Option<Stroke>,
    /// The category axis line (the bottom border of the plot area), when shown.
    pub axis_line: Option<Stroke>,
    /// Text of the axis labels.
    pub labels: CharStyle,
    /// Text of the legend.
    pub legend: CharStyle,
    /// Text of value labels on wedges, bars and points.
    pub value_labels: CharStyle,
    /// Gap between category groups, in percent of a bar's width.
    pub group_gap: Option<f64>,
    /// Gap between the bars of a group, in percent of a bar's width.
    pub bar_gap: Option<f64>,
    /// Pie value labels show percentages of the total.
    pub pie_percent: bool,
}

impl Chart {
    /// An empty chart of `kind`: no data, default style.
    #[must_use]
    pub(crate) fn new(kind: ChartKind) -> Self {
        Self {
            kind,
            stacked: false,
            three_d: false,
            view: None,
            frame: None,
            legend: None,
            title: None,
            categories: Vec::new(),
            series: Vec::new(),
            value_axis: ValueAxis::default(),
            style: ChartStyle::default(),
        }
    }

    /// How series `index` is drawn: its own kind in a mixed chart, else the chart's.
    #[must_use]
    pub fn series_kind(&self, index: usize) -> ChartKind {
        match self.kind {
            ChartKind::Mixed => self
                .series
                .get(index)
                .and_then(|s| s.kind)
                .unwrap_or(ChartKind::Column),
            kind => kind,
        }
    }
}

/// Splits a data grid into series: `rows` x `columns` values, row-major. When
/// `by_row`, each row is a series and the columns are the categories; otherwise the
/// other way round. Scatter charts take the series two at a time as (x, y).
pub(crate) fn grid_series(
    kind: ChartKind,
    row_names: Vec<String>,
    column_names: Vec<String>,
    values: &[Vec<Option<f64>>],
    by_row: bool,
) -> (Vec<String>, Vec<ChartSeries>) {
    let cell = |r: usize, c: usize| values.get(r).and_then(|row| row.get(c)).copied().flatten();
    let (names, categories) = if by_row {
        (row_names, column_names)
    } else {
        (column_names, row_names)
    };
    let value_at = |s: usize, k: usize| if by_row { cell(s, k) } else { cell(k, s) };
    let line = |s: usize| (0..categories.len()).map(|k| value_at(s, k)).collect::<Vec<_>>();
    let series = if kind == ChartKind::Scatter {
        (0..names.len() / 2)
            .map(|pair| ChartSeries {
                // Keynote names pair k after name k (its picture of dir 5 slide 17).
                name: names[pair].clone(),
                x_values: line(pair * 2),
                values: line(pair * 2 + 1),
                ..ChartSeries::default()
            })
            .collect()
    } else {
        names
            .iter()
            .enumerate()
            .map(|(s, name)| ChartSeries {
                name: name.clone(),
                values: line(s),
                ..ChartSeries::default()
            })
            .collect()
    };
    (categories, series)
}

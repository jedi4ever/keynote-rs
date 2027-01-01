//! Series from a chart's data grid (facts: `docs/format/charts.md`).

use crate::chart::{ChartKind, ChartSeries};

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

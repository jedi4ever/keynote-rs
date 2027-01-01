//! Value ranges of a chart's axes from its data (ADR 0023, ADR 0042).

use keynote::{AutoRange, Chart};

use crate::chart_scale::Scale;

/// Lowest and highest value series `pick` plots (stacked sums when `stacked`).
pub(crate) fn data_range(chart: &Chart, pick: &dyn Fn(usize) -> bool, stacked: bool) -> (f64, f64) {
    let (mut low, mut high) = (0.0_f64, 0.0_f64);
    let picked: Vec<usize> = (0..chart.series.len()).filter(|&i| pick(i)).collect();
    for k in 0..chart.categories.len() {
        let values = picked
            .iter()
            .filter_map(|&i| chart.series[i].values.get(k).copied().flatten());
        if stacked {
            let (neg, pos) = values.fold(
                (0.0, 0.0),
                |(n, p), v| if v < 0.0 { (n + v, p) } else { (n, p + v) },
            );
            (low, high) = (low.min(neg), high.max(pos));
        } else {
            for v in values {
                (low, high) = (low.min(v), high.max(v));
            }
        }
    }
    (low, high)
}

/// The value axis of the series `pick` plots: automatic, unless the user set its range.
pub(crate) fn scale_for(chart: &Chart, pick: &dyn Fn(usize) -> bool) -> Scale {
    let (low, high) = data_range(chart, pick, chart.stacked);
    let axis = &chart.value_axis;
    match axis.auto_range {
        AutoRange::NiceStep => Scale::fit(low, high, axis.min, axis.max, axis.steps),
        AutoRange::TwoDigits => Scale::fit_quarter(low, high, axis.min, axis.max, axis.steps),
    }
}

/// The second value axis: from 0 (or its lowest value) to its highest value in the first
/// axis' number of steps (Keynote's pictures of dir 5 slide 19: 0 to 70 in steps of 17.5).
pub(crate) fn second_scale(chart: &Chart) -> Scale {
    let (low, high) = data_range(chart, &|i| chart.series[i].second_axis, chart.stacked);
    Scale::to_highest(low, high, chart.value_axis.steps)
}

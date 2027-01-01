//! Value axis ranges: Keynote's automatic range is `steps` equal steps from 0 (or from a
//! "nice" minimum below 0), each step the smallest of 1, 2, 2.5 or 5 x 10^k that covers
//! the data (fitted on Keynote's thumbnails of dir 5 `charts.key`, ADR 0023).

/// A value range split into equal steps.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Scale {
    pub min: f64,
    pub max: f64,
    pub steps: u32,
}

/// The smallest of 1, 2, 2.5, 5 x 10^k at or above `raw` (> 0).
fn nice_step(raw: f64) -> f64 {
    let power = 10f64.powf(raw.log10().floor());
    [1.0, 2.0, 2.5, 5.0, 10.0]
        .iter()
        .map(|m| m * power)
        .find(|s| *s >= raw * (1.0 - 1e-9))
        .unwrap_or(10.0 * power)
}

impl Scale {
    /// The range for data between `low` and `high`; `min` / `max` set by the user win.
    pub(crate) fn fit(low: f64, high: f64, min: Option<f64>, max: Option<f64>, steps: Option<u32>) -> Self {
        let steps = steps.unwrap_or(4).clamp(1, 100);
        let low = min.unwrap_or_else(|| low.min(0.0));
        let high = max.unwrap_or_else(|| high.max(0.0));
        let span = (high - low).max(f64::EPSILON);
        if let (Some(min), Some(max)) = (min, max) {
            return Self { min, max, steps };
        }
        let step = nice_step(span / f64::from(steps));
        let min = min.unwrap_or_else(|| (low / step).floor() * step);
        let mut max = max.unwrap_or_else(|| min + step * f64::from(steps));
        if max < high {
            max = min + nice_step((high - min) / f64::from(steps)) * f64::from(steps);
        }
        Self { min, max, steps }
    }

    /// The Keynote 6+ automatic range: each step rounded up to a multiple of 0.25 x 10^k
    /// (steps up to 2.5 x 10^k) or of 0.5 x 10^k (larger ones); `min` / `max` set by the
    /// user win (downloaded decks' thumbnails: 25,103 -> 26000, 2,285 -> 2400, 96 -> 100).
    pub(crate) fn fit_quarter(
        low: f64,
        high: f64,
        min: Option<f64>,
        max: Option<f64>,
        steps: Option<u32>,
    ) -> Self {
        let steps = steps.unwrap_or(4).clamp(1, 100);
        let low = min.unwrap_or_else(|| low.min(0.0));
        let high = max.unwrap_or_else(|| high.max(0.0));
        if let (Some(min), Some(max)) = (min, max) {
            return Self { min, max, steps };
        }
        let raw = ((high - low) / f64::from(steps)).max(f64::EPSILON);
        let power = 10f64.powf(raw.log10().floor());
        let grain = if raw / power <= 2.5 { 0.25 } else { 0.5 };
        let step = (raw / power / grain - 1e-9).ceil() * grain * power;
        let min = min.unwrap_or_else(|| (low / step + 1e-9).floor() * step);
        let max = max.unwrap_or_else(|| min + step * f64::from(steps));
        Self { min, max, steps }
    }

    /// From `low` (0 unless below) to exactly `high`, in `steps` equal steps (a chart's
    /// second value axis in Keynote's pictures, ADR 0042).
    pub(crate) fn to_highest(low: f64, high: f64, steps: Option<u32>) -> Self {
        let steps = steps.unwrap_or(4).clamp(1, 100);
        let min = low.min(0.0);
        let max = if high > min { high } else { min + 1.0 };
        Self { min, max, steps }
    }

    /// Where `value` falls, from 0.0 (min) to 1.0 (max).
    pub(crate) fn fraction(&self, value: f64) -> f64 {
        let span = self.max - self.min;
        if span.abs() < f64::EPSILON {
            0.0
        } else {
            (value - self.min) / span
        }
    }

    /// The gridline values from min to max.
    pub(crate) fn ticks(&self) -> Vec<f64> {
        let step = (self.max - self.min) / f64::from(self.steps);
        (0..=self.steps).map(|i| self.min + step * f64::from(i)).collect()
    }
}

/// A tick or value label: whole numbers without decimals, others with up to two.
pub(crate) fn number_label(value: f64) -> String {
    let rounded = (value * 100.0).round() / 100.0;
    if (rounded - rounded.round()).abs() < 1e-9 {
        format!("{}", rounded.round())
    } else {
        format!("{rounded}")
    }
}

#[cfg(test)]
mod tests {
    use super::{number_label, Scale};

    #[test]
    fn ranges_match_keynotes_automatic_axes() {
        // dir 5 charts.key: 96 -> 0..100, stacked 191 -> 0..200, 70 -> 0..80, 20 -> 0..20.
        for (high, top) in [(96.0, 100.0), (191.0, 200.0), (70.0, 80.0), (20.0, 20.0)] {
            assert_eq!(Scale::fit(0.0, high, None, None, Some(4)).max, top, "{high}");
        }
        let negative = Scale::fit(-30.0, 50.0, None, None, Some(4));
        assert!(negative.min <= -30.0 && negative.max >= 50.0, "{negative:?}");
        assert_eq!(
            Scale::fit(0.0, 7.0, Some(0.0), Some(10.0), Some(5)).ticks().len(),
            6
        );
    }

    #[test]
    fn labels_drop_needless_decimals() {
        assert_eq!(number_label(25.0), "25");
        assert_eq!(number_label(2.5), "2.5");
        assert_eq!(number_label(-0.333_333), "-0.33");
    }
}

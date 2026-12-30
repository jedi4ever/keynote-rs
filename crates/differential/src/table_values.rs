//! Is our cell value what libetonyek printed? libetonyek formats values itself (`1e+01`,
//! `10%`, `1/1/2010 12:30`, `10:0:0`), so its text is parsed back and compared to our value.

use keynote::CellValue;

use crate::text_compare::normalise;

/// How one cell compares.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum CellVerdict {
    Same,
    /// We hold a value where libetonyek printed nothing.
    OursOnly,
    Different,
}

pub(crate) fn compare_value(ours: &CellValue, theirs: &str) -> CellVerdict {
    let theirs = normalise(theirs);
    let same = |ok: bool| {
        if ok {
            CellVerdict::Same
        } else {
            CellVerdict::Different
        }
    };
    match ours {
        CellValue::Empty | CellValue::Unread | CellValue::Covered => same(theirs.is_empty()),
        _ if theirs.is_empty() => CellVerdict::OursOnly,
        CellValue::Text(text) => same(normalise(text) == theirs),
        CellValue::Bool(value) => same(matches!(
            (value, theirs.as_str()),
            (true, "true" | "1") | (false, "false" | "0")
        )),
        CellValue::Number(value) => same(number_matches(*value, &theirs)),
        CellValue::Date(seconds) => same(date_matches(*seconds, &theirs)),
        CellValue::Duration(seconds) => same(duration_matches(*seconds, &theirs)),
    }
}

/// The leading number of `text` and how many significant digits it shows.
fn leading_number(text: &str) -> Option<(f64, i32)> {
    let end = text
        .char_indices()
        .find(|(i, c)| !(c.is_ascii_digit() || *c == '.' || (*c == '-' && *i == 0) || "eE+".contains(*c)))
        .map_or(text.len(), |(i, _)| i);
    let number = &text[..end];
    let mantissa = number.split(['e', 'E']).next().unwrap_or("");
    let digits = mantissa.chars().filter(char::is_ascii_digit).collect::<String>();
    let significant = i32::try_from(digits.trim_start_matches('0').len().max(1)).unwrap_or(1);
    Some((number.parse().ok()?, significant))
}

fn number_matches(value: f64, theirs: &str) -> bool {
    let Some((mut shown, digits)) = leading_number(theirs) else {
        return false;
    };
    if theirs.ends_with('%') {
        shown /= 100.0;
    }
    #[allow(clippy::cast_possible_truncation)] // a decimal exponent of an f64 fits i32
    let round = |v: f64| {
        if v == 0.0 {
            return 0.0;
        }
        let scale = 10f64.powi(digits - 1 - v.abs().log10().floor() as i32);
        (v * scale).round() / scale
    };
    (round(value) - round(shown)).abs() <= 1e-9 * shown.abs().max(1.0)
}

fn date_matches(seconds: f64, theirs: &str) -> bool {
    let (year, month, day, hour, minute, _) = keynote::calendar(seconds);
    let mut parts = theirs.split(' ');
    let date: Vec<i64> = parts
        .next()
        .unwrap_or("")
        .split('/')
        .filter_map(|p| p.parse().ok())
        .collect();
    if date != [i64::from(month), i64::from(day), year] {
        return false;
    }
    match parts.next() {
        None => true,
        Some(time) => {
            let hm: Vec<u32> = time.split(':').filter_map(|p| p.parse().ok()).collect();
            hm == [hour, minute]
        }
    }
}

fn duration_matches(seconds: f64, theirs: &str) -> bool {
    let parts: Vec<f64> = theirs.split(':').filter_map(|p| p.parse().ok()).collect();
    match parts.as_slice() {
        [h, m, s] => ((h * 3600.0 + m * 60.0 + s) - seconds).abs() < 1.0,
        _ => number_matches(seconds, theirs),
    }
}

#[cfg(test)]
mod tests {
    use super::{compare_value, CellVerdict};
    use keynote::CellValue;

    #[test]
    fn reads_libetonyek_formatting_back() {
        assert_eq!(
            compare_value(&CellValue::Number(10.0), "1e+01"),
            CellVerdict::Same
        );
        assert_eq!(compare_value(&CellValue::Number(0.1), "10%"), CellVerdict::Same);
        assert_eq!(
            compare_value(&CellValue::Number(10.0), "10.000000CZK"),
            CellVerdict::Same
        );
        assert_eq!(
            compare_value(&CellValue::Number(0.41666), "0.4"),
            CellVerdict::Same
        );
        assert_eq!(
            compare_value(&CellValue::Number(3.0), "4"),
            CellVerdict::Different
        );
        assert_eq!(
            compare_value(&CellValue::Date(0.0), "1/1/2001"),
            CellVerdict::Same
        );
        assert_eq!(
            compare_value(&CellValue::Date(45_000.0), "1/1/2001 12:30"),
            CellVerdict::Same
        );
        assert_eq!(
            compare_value(&CellValue::Duration(36_000.0), "10:0:0"),
            CellVerdict::Same
        );
        assert_eq!(compare_value(&CellValue::Bool(true), "true"), CellVerdict::Same);
        assert_eq!(compare_value(&CellValue::Number(3.0), ""), CellVerdict::OursOnly);
    }
}

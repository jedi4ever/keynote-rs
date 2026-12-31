//! Axis and value labels in a chart's stored number format (ADR 0042): the subset of
//! Keynote's ICU-style patterns its charts store: literal prefix and suffix (quoted text,
//! `¤` currency, `%` percent: times 100), `0` / `#` digits and decimals. Digits are grouped
//! in threes when the format's thousands flag is set. The decimal mark is `.`: the
//! reader's locale is not stored (Keynote's own pictures show the author's `,`).

use keynote::{Chart, ChartSeries, NumberFormat};

use crate::chart_scale::number_label;

/// The label for `value`: in `format` when stored, else as before (up to two decimals).
pub(crate) fn format_value(value: f64, format: Option<&NumberFormat>) -> String {
    let Some(format) = format.filter(|f| !f.pattern.is_empty()) else {
        return number_label(value);
    };
    let mut sections = format.pattern.split(';');
    let positive = sections.next().unwrap_or_default();
    let (section, value, minus) = match sections.next() {
        Some(negative) if value < 0.0 => (negative, -value, ""),
        _ if value < 0.0 => (positive, -value, "-"),
        _ => (positive, value, ""),
    };
    let parts = Section::parse(section);
    let scaled = if parts.percent { value * 100.0 } else { value };
    let symbol = currency(format.currency.as_deref());
    let text = |s: &str| s.replace('\u{a4}', &symbol);
    format!(
        "{minus}{}{}{}",
        text(&parts.prefix),
        digits(scaled, parts.min_decimals, parts.max_decimals, format.thousands),
        text(&parts.suffix)
    )
}

/// A pie wedge's label: its share of `total` when the chart shows percentages (in the
/// series' format when that is a percentage, else whole percent), else its value.
pub(crate) fn pie_label(chart: &Chart, series: &ChartSeries, value: f64, total: f64) -> String {
    let format = series.label_format.as_ref();
    if !chart.style.pie_percent {
        return format_value(value, format);
    }
    match format.filter(|f| f.pattern.contains('%')) {
        Some(format) => format_value(value / total, Some(format)),
        None => format!("{}%", (value / total * 100.0).round()),
    }
}

/// A currency code's sign where it is the common one, else the code itself.
fn currency(code: Option<&str>) -> String {
    match code {
        Some("USD") => "$".to_owned(),
        Some("EUR") => "\u{20ac}".to_owned(),
        Some("GBP") => "\u{a3}".to_owned(),
        Some("JPY") => "\u{a5}".to_owned(),
        Some(other) => format!("{other}\u{a0}"),
        None => String::new(),
    }
}

/// One `;` part of a pattern: text before and after the digits, and the decimals.
#[derive(Debug, Default, PartialEq)]
struct Section {
    prefix: String,
    suffix: String,
    min_decimals: usize,
    max_decimals: usize,
    percent: bool,
}

impl Section {
    fn parse(pattern: &str) -> Self {
        let mut out = Self::default();
        let (mut in_digits, mut after_point, mut quoted) = (false, false, false);
        let mut chars = pattern.chars().peekable();
        while let Some(c) = chars.next() {
            let mut text = None;
            if c == '\'' {
                if chars.peek() == Some(&'\'') {
                    chars.next();
                    text = Some('\'');
                } else {
                    quoted = !quoted;
                }
            } else if !quoted && out.suffix.is_empty() && matches!(c, '#' | '0' | ',' | '.') {
                in_digits = true;
                match c {
                    '.' => after_point = true,
                    '0' if after_point => out.min_decimals += 1,
                    '#' if after_point => out.max_decimals += 1,
                    _ => {}
                }
            } else {
                out.percent |= !quoted && c == '%';
                text = Some(c);
            }
            if let Some(c) = text {
                if in_digits {
                    out.suffix.push(c);
                } else {
                    out.prefix.push(c);
                }
            }
        }
        out.max_decimals += out.min_decimals;
        out
    }
}

/// `value` (not negative) rounded to at most `max` decimals, keeping at least `min`.
fn digits(value: f64, min: usize, max: usize, thousands: bool) -> String {
    let fixed = format!("{value:.max$}");
    let (whole, fraction) = fixed.split_once('.').unwrap_or((&fixed, ""));
    let mut fraction = fraction.to_owned();
    while fraction.len() > min && fraction.ends_with('0') {
        fraction.pop();
    }
    let whole = if thousands { group(whole) } else { whole.to_owned() };
    if fraction.is_empty() {
        whole
    } else {
        format!("{whole}.{fraction}")
    }
}

fn group(whole: &str) -> String {
    let mut out = String::new();
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::format_value;
    use keynote::NumberFormat;

    fn fmt(pattern: &str, thousands: bool, currency: Option<&str>) -> NumberFormat {
        NumberFormat {
            pattern: pattern.to_owned(),
            thousands,
            currency: currency.map(str::to_owned),
            ..NumberFormat::default()
        }
    }

    #[test]
    fn keynote_5_theme_formats() {
        // The value axis default: up to three decimals, no grouping (flag off).
        let axis = fmt("#,##0.###;-#,##0.###", false, Some("CZK"));
        assert_eq!(format_value(17.5, Some(&axis)), "17.5");
        assert_eq!(format_value(1234.0, Some(&axis)), "1234");
        assert_eq!(format_value(-0.125, Some(&axis)), "-0.125");
        assert_eq!(format_value(2.0 / 3.0, Some(&axis)), "0.667");
        // Pie labels: a share in percent, a no-break space before the sign.
        let percent = fmt("#,##0\u{a0}%;-#,##0\u{a0}%", false, Some("CZK"));
        assert_eq!(format_value(0.236, Some(&percent)), "24\u{a0}%");
    }

    #[test]
    fn currency_quotes_and_grouping() {
        let usd = fmt("\u{a4}#,##0.00;-\u{a4}#,##0.00", true, Some("USD"));
        assert_eq!(format_value(1234.5, Some(&usd)), "$1,234.50");
        assert_eq!(format_value(-3.0, Some(&usd)), "-$3.00");
        // A Numbers '09 custom format: quoted text after the digits.
        let custom = fmt("#,###'$$'", true, Some("USD"));
        assert_eq!(format_value(1_500_000.0, Some(&custom)), "1,500,000$$");
        assert_eq!(format_value(2.5, None), "2.5");
    }
}

//! A cell's value as Keynote shows it, by its [`CellFormat`].

use crate::cell_format::{CellFormat, FormatKind, NumberLocale};
use crate::CellValue;

/// The shown text of `value` under `format` (see [`crate::Cell::shown_text`]).
pub(crate) fn shown_text(value: &CellValue, format: Option<&CellFormat>) -> String {
    match (value, format) {
        (CellValue::Empty | CellValue::Covered | CellValue::Unread, _) => String::new(),
        (CellValue::Text(text), _) => text.clone(),
        (CellValue::Number(n), Some(f)) => number(*n, f),
        (CellValue::Date(seconds), Some(f)) if f.kind == FormatKind::Date => {
            f.pattern.as_deref().map_or_else(
                || plain_date(*seconds),
                |p| crate::cell_display_date::date(*seconds, p),
            )
        }
        (CellValue::Duration(seconds), Some(f)) if f.kind == FormatKind::Duration => {
            crate::cell_display_date::duration(*seconds, f.duration_units.unwrap_or((16, 4)))
        }
        (CellValue::Number(n), None) | (CellValue::Duration(n), _) => plain(*n),
        (CellValue::Bool(b), _) => if *b { "TRUE" } else { "FALSE" }.to_owned(),
        (CellValue::Date(seconds), _) => plain_date(*seconds),
    }
}

/// A number without a format, or with automatic decimal places: the shortest text that
/// reads back as the stored number.
fn plain(n: f64) -> String {
    format!("{n}")
}

/// Automatic decimal places under a format: up to ten, without trailing zeros, so that
/// arithmetic noise (0.482 x 100 = 48.199999999999996) does not show.
fn automatic(n: f64) -> String {
    let fixed = format!("{n:.10}");
    let trimmed = fixed.trim_end_matches('0').trim_end_matches('.');
    if trimmed == "-0" {
        "0".to_owned()
    } else {
        trimmed.to_owned()
    }
}

fn plain_date(seconds: f64) -> String {
    let (y, mo, d, h, mi, s) = crate::calendar(seconds);
    format!("{y:04}-{mo:02}-{d:02} {h:02}:{mi:02}:{s:02}")
}

fn number(n: f64, format: &CellFormat) -> String {
    let locale = &format.locale;
    match format.kind {
        FormatKind::Currency => currency(n, format),
        FormatKind::Percentage => {
            let digits = grouped(n.abs() * 100.0, format.decimals, format.thousands, locale);
            let spaced = locale.percent_pattern.contains(['\u{a0}', ' ']);
            format!("{}{digits}{}%", sign(n), if spaced { "\u{a0}" } else { "" })
        }
        FormatKind::Scientific => scientific(n, format.decimals.unwrap_or(0), locale),
        FormatKind::Fraction => crate::cell_display_date::fraction(n, format.fraction.unwrap_or(-3)),
        FormatKind::Base => {
            let (base, digits) = format.base.unwrap_or((10, 0));
            base_text(n, base, digits)
        }
        FormatKind::Number => format!(
            "{}{}",
            sign(n),
            grouped(n.abs(), format.decimals, format.thousands, locale)
        ),
        _ => plain(n),
    }
}

fn sign(n: f64) -> &'static str {
    if n < 0.0 {
        "-"
    } else {
        ""
    }
}

/// `n` (not negative) with `decimals` places (`None` = as needed), grouped by thousands.
fn grouped(n: f64, decimals: Option<u32>, thousands: bool, locale: &NumberLocale) -> String {
    let text = match decimals {
        Some(places) => format!("{n:.*}", places as usize),
        None => automatic(n),
    };
    let (whole, fraction) = text.split_once('.').unwrap_or((&text, ""));
    let mut out = String::new();
    for (i, digit) in whole.chars().enumerate() {
        if thousands && i > 0 && (whole.len() - i) % 3 == 0 {
            out.push_str(&locale.grouping);
        }
        out.push(digit);
    }
    if !fraction.is_empty() {
        out.push_str(&locale.decimal);
        out.push_str(fraction);
    }
    out
}

fn currency(n: f64, format: &CellFormat) -> String {
    let locale = &format.locale;
    let code = format.currency.as_deref().unwrap_or("USD");
    let symbol = locale
        .currency_symbols
        .iter()
        .find(|(c, _)| c == code)
        .map_or_else(|| builtin_symbol(code).to_owned(), |(_, s)| s.clone());
    let amount = grouped(
        n.abs(),
        Some(format.decimals.unwrap_or(2)),
        format.thousands,
        locale,
    );
    let pattern = &locale.currency_pattern;
    match pattern.find('¤') {
        Some(at) if at > 0 => {
            let spaced = pattern[..at].ends_with(['\u{a0}', ' ']);
            format!(
                "{}{amount}{}{symbol}",
                sign(n),
                if spaced { "\u{a0}" } else { "" }
            )
        }
        _ => format!("{}{symbol}{amount}", sign(n)),
    }
}

/// Symbols of common currencies when the deck stores none; other codes show as the code.
fn builtin_symbol(code: &str) -> &str {
    match code {
        "USD" => "$",
        "EUR" => "€",
        "GBP" => "£",
        "JPY" | "CNY" => "¥",
        _ => code,
    }
}

/// `3E+06`: mantissa with `decimals` places, `E`, sign and at least two exponent digits.
fn scientific(n: f64, decimals: u32, locale: &NumberLocale) -> String {
    if n == 0.0 {
        return format!("{}E+00", grouped(0.0, Some(decimals), false, locale));
    }
    #[allow(clippy::cast_possible_truncation)] // the decimal exponent of an f64 fits i32
    let mut exponent = n.abs().log10().floor() as i32;
    let mut mantissa = n.abs() / 10f64.powi(exponent);
    let scale = 10f64.powi(i32::try_from(decimals).unwrap_or(0));
    if (mantissa * scale).round() / scale >= 10.0 {
        mantissa /= 10.0;
        exponent += 1;
    }
    let sign_e = if exponent < 0 { '-' } else { '+' };
    format!(
        "{}{}E{sign_e}{:02}",
        sign(n),
        grouped(mantissa, Some(decimals), false, locale),
        exponent.abs()
    )
}

/// An integer in `base` (2-36), padded with zeros to `digits`.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // rounded, sign split off
fn base_text(n: f64, base: u32, digits: u32) -> String {
    let base = base.clamp(2, 36);
    let mut value = n.abs().round() as u64;
    let mut out = Vec::new();
    while value > 0 || out.is_empty() {
        out.push(
            char::from_digit((value % u64::from(base)) as u32, base)
                .unwrap_or('0')
                .to_ascii_uppercase(),
        );
        value /= u64::from(base);
    }
    while out.len() < digits as usize {
        out.push('0');
    }
    out.reverse();
    format!("{}{}", sign(n), out.into_iter().collect::<String>())
}

//! Shown text by format. Expected strings are what Apple's own preview of public files
//! shows (libetonyek corpus `Numbers/6/cell-formats.numbers` preview.jpg, cupertino-files
//! fixture `demo07-rules-round3.numbers` preview.jpg), or plain pattern facts.

use crate::cell_display::shown_text;
use crate::cell_format::{CellFormat, FormatKind, NumberLocale};
use crate::CellValue;

fn with(kind: FormatKind, edit: impl FnOnce(&mut CellFormat)) -> CellFormat {
    let mut format = CellFormat::new(kind);
    edit(&mut format);
    format
}

fn comma_locale() -> NumberLocale {
    NumberLocale {
        decimal: ",".into(),
        grouping: ".".into(),
        currency_symbols: vec![("USD".into(), "US$".into())],
        currency_pattern: "¤#,##0.00".into(),
        percent_pattern: "#,##0\u{a0}%".into(),
    }
}

fn number(n: f64, format: &CellFormat) -> String {
    shown_text(&CellValue::Number(n), Some(format))
}

#[test]
fn numbers_currency_and_percentages_follow_the_format_and_locale() {
    let whole = with(FormatKind::Number, |f| f.decimals = Some(0));
    assert_eq!(number(1.0, &whole), "1");
    let money = with(FormatKind::Currency, |f| {
        f.decimals = Some(2);
        f.currency = Some("USD".into());
        f.locale = comma_locale();
    });
    assert_eq!(number(22.0, &money), "US$22,00");
    let percent = with(FormatKind::Percentage, |f| {
        f.decimals = Some(2);
        f.locale = comma_locale();
    });
    assert_eq!(number(0.57, &percent), "57,00\u{a0}%");
    let grouped = with(FormatKind::Number, |f| {
        f.decimals = Some(2);
        f.thousands = true;
    });
    assert_eq!(number(-1_234_567.891, &grouped), "-1,234,567.89");
    let euro = with(FormatKind::Currency, |f| {
        f.currency = Some("EUR".into());
        f.locale.currency_pattern = "#,##0.00\u{a0}¤".into();
    });
    assert_eq!(number(5.5, &euro), "5.50\u{a0}€");
    assert_eq!(
        number(0.25, &CellFormat::new(FormatKind::Number)),
        "0.25",
        "automatic places"
    );
    // cupertino-files fixture iwork-mcp-v14.5-earnings.numbers, Apple's preview: `48.2%`,
    // `$2.84` (percentage with automatic places, USD with two).
    assert_eq!(number(0.482, &CellFormat::new(FormatKind::Percentage)), "48.2%");
    let usd = with(FormatKind::Currency, |f| {
        f.decimals = Some(2);
        f.currency = Some("USD".into());
    });
    assert_eq!(number(2.84, &usd), "$2.84");
}

#[test]
fn scientific_fraction_and_base() {
    assert_eq!(
        number(3_400_000.0, &CellFormat::new(FormatKind::Scientific)),
        "3E+06"
    );
    let two = with(FormatKind::Scientific, |f| f.decimals = Some(2));
    assert_eq!(number(0.000_123_4, &two), "1.23E-04");
    assert_eq!(number(0.54, &CellFormat::new(FormatKind::Fraction)), "27/50");
    let thirds = with(FormatKind::Fraction, |f| f.fraction = Some(-1));
    assert_eq!(number(2.333, &thirds), "2 1/3");
    let quarters = with(FormatKind::Fraction, |f| f.fraction = Some(4));
    assert_eq!(
        number(23.5, &quarters),
        "23 2/4",
        "a fixed denominator is not reduced"
    );
    let base = with(FormatKind::Base, |f| f.base = Some((10, 0)));
    assert_eq!(number(234.0, &base), "234");
    let hex = with(FormatKind::Base, |f| f.base = Some((16, 4)));
    assert_eq!(number(255.0, &hex), "00FF");
}

#[test]
fn dates_and_durations() {
    let date = with(FormatKind::Date, |f| f.pattern = Some("M/d/yy h:mm a".into()));
    // 347241600 s after 2001-01-01 is 2012-01-03 00:00 (Numbers/6 cell-formats, row 2).
    assert_eq!(
        shown_text(&CellValue::Date(347_241_600.0), Some(&date)),
        "1/3/12 12:00 AM"
    );
    let long = with(FormatKind::Date, |f| {
        f.pattern = Some("EEEE d MMMM yyyy 'at' HH:mm".into());
    });
    assert_eq!(
        shown_text(&CellValue::Date(0.0), Some(&long)),
        "Monday 1 January 2001 at 00:00"
    );
    let duration = with(FormatKind::Duration, |f| f.duration_units = Some((16, 4)));
    assert_eq!(
        shown_text(&CellValue::Duration(298_598_400.0), Some(&duration)),
        "82944h 0m 0s"
    );
}

#[test]
fn values_without_a_format_stay_plain() {
    assert_eq!(
        shown_text(&CellValue::Number(0.416_666_666_666_667), None),
        "0.416666666666667"
    );
    assert_eq!(shown_text(&CellValue::Bool(true), None), "TRUE");
    assert_eq!(shown_text(&CellValue::Unread, None), "");
    assert_eq!(shown_text(&CellValue::Date(0.0), None), "2001-01-01 00:00:00");
}

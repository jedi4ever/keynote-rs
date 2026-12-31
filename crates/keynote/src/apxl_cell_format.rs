//! Keynote 2-5 cell formats (facts: `docs/format/apxl-tables.md`, "Cell formats"): a cell
//! style's `SFTCellStylePropertyFormatType` (the same kind codes as Keynote 6+: 256 number,
//! 257 currency, 258 percentage, 259 scientific, 260 text, 261 date, 262 fraction, 263
//! checkbox, 268 duration, 269 base) with its `SFTCellStylePropertyNumberFormat`
//! (`number-format`), `SFTCellStylePropertyDateTimeFormat` (`date-format fmt`) or
//! `SFTCellStylePropertyDurationFormat` (`duration-format fmt`).

use crate::apxl_drawables::Context;
use crate::apxl_styles::{lookup, number};
use crate::cell_format::{CellFormat, FormatKind};
use crate::xml_tree::Element;

/// Decimal places Keynote 5 stores for "automatic".
const AUTOMATIC_PLACES: u32 = 65534;

/// The format of a cell style chain, when it names a kind.
pub(crate) fn format(context: &Context<'_, '_>, chain: &[&Element]) -> Option<CellFormat> {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // a small kind code
    let code = lookup(chain, "SFTCellStylePropertyFormatType", number)? as u32;
    let kind = match code {
        256 => FormatKind::Number,
        257 => FormatKind::Currency,
        258 => FormatKind::Percentage,
        259 => FormatKind::Scientific,
        260 => FormatKind::Text,
        261 => FormatKind::Date,
        262 => FormatKind::Fraction,
        263 => FormatKind::Checkbox,
        268 => FormatKind::Duration,
        269 => FormatKind::Base,
        _ => return None,
    };
    let mut out = CellFormat::new(kind);
    let stored = |name: &str| lookup(chain, name, |v| Some(context.styles.resolve(v)));
    if let Some(n) = stored("SFTCellStylePropertyNumberFormat") {
        let attribute = |name: &str| n.attribute(name);
        out.decimals = attribute("format-decimal-places")
            .and_then(|v| v.parse().ok())
            .filter(|d| *d != AUTOMATIC_PLACES && *d < 100);
        out.thousands = attribute("format-show-thousands-separator") == Some("true");
        out.currency = attribute("format-currency-code").map(str::to_owned);
        out.fraction = attribute("format-fraction-accuracy").and_then(|v| v.parse().ok());
        if let Some(positive) = attribute("format-string").and_then(|s| s.split(';').next()) {
            positive.clone_into(&mut out.locale.currency_pattern);
            positive.clone_into(&mut out.locale.percent_pattern);
        }
    }
    if kind == FormatKind::Date {
        out.pattern = stored("SFTCellStylePropertyDateTimeFormat")
            .and_then(|d| d.attribute("fmt"))
            .map(str::to_owned);
    }
    if kind == FormatKind::Duration {
        out.duration_units = stored("SFTCellStylePropertyDurationFormat")
            .and_then(|d| d.attribute("fmt"))
            .and_then(duration_units);
    }
    Some(out)
}

/// (smallest, largest) unit bits of a duration pattern such as `hhh mmm sss`: letters
/// `w d h m s` = weeks, days, hours, minutes, seconds.
fn duration_units(pattern: &str) -> Option<(u32, u32)> {
    let bits: Vec<u32> = pattern
        .chars()
        .filter_map(|c| match c {
            'w' => Some(1),
            'd' => Some(2),
            'h' => Some(4),
            'm' => Some(8),
            's' => Some(16),
            _ => None,
        })
        .collect();
    Some((*bits.iter().max()?, *bits.iter().min()?))
}

#[cfg(test)]
mod tests {
    use super::duration_units;

    #[test]
    fn duration_patterns_name_their_units() {
        // corpus: dir 5 `table-format.key`, `SFUDurationFormat-1`
        assert_eq!(duration_units("hhh mmm sss"), Some((16, 4)));
        assert_eq!(duration_units("dd"), Some((2, 2)));
        assert_eq!(duration_units(""), None);
    }
}

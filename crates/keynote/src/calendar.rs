//! Converts the dates of table cells (seconds since 2001-01-01 UTC, the reference date of
//! Apple's Foundation framework) to and from calendar dates.

/// Days from 1970-01-01 to 2001-01-01.
const REFERENCE_DAYS: i64 = 11_323;

/// The UTC calendar date and time `(year, month, day, hour, minute, second)` of `seconds`
/// after 2001-01-01 00:00 UTC; fractions of a second are dropped.
#[must_use]
#[allow(clippy::cast_possible_truncation)] // dates far outside i64 seconds are not dates
pub fn calendar(seconds: f64) -> (i64, u32, u32, u32, u32, u32) {
    let total = seconds.floor() as i64;
    let days = total.div_euclid(86_400) + REFERENCE_DAYS;
    let secs = total.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    let hms = u32::try_from(secs).unwrap_or(0);
    (year, month, day, hms / 3600, hms / 60 % 60, hms % 60)
}

/// Seconds after 2001-01-01 00:00 UTC for an ISO 8601 date such as
/// `2010-01-01T00:00:00+0000` (Keynote 4 cells); `None` if it does not have that shape.
pub(crate) fn from_iso(text: &str) -> Option<f64> {
    let number = |range: std::ops::Range<usize>| text.get(range)?.parse::<i64>().ok();
    let (year, month, day) = (number(0..4)?, number(5..7)?, number(8..10)?);
    let (hour, minute, second) = (number(11..13)?, number(14..16)?, number(17..19)?);
    let offset = match text.get(19..) {
        None | Some("" | "Z") => 0,
        Some(zone) => {
            let sign = match zone.as_bytes().first()? {
                b'+' => 1,
                b'-' => -1,
                _ => return None,
            };
            let digits: String = zone[1..].chars().filter(char::is_ascii_digit).collect();
            let hours = digits.get(0..2)?.parse::<i64>().ok()?;
            let minutes = digits.get(2..4).map_or(Some(0), |m| m.parse::<i64>().ok())?;
            sign * (hours * 3600 + minutes * 60)
        }
    };
    let valid =
        (1..=12).contains(&month) && (1..=31).contains(&day) && hour < 24 && minute < 60 && second < 61;
    if !valid {
        return None;
    }
    let days = days_from_civil(year, month, day) - REFERENCE_DAYS;
    #[allow(clippy::cast_precision_loss)] // whole seconds of realistic dates fit f64 exactly
    Some((days * 86_400 + hour * 3600 + minute * 60 + second - offset) as f64)
}

// Howard Hinnant's public-domain civil calendar algorithms (days since 1970-01-01).
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // month and day are small
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (yoe + era * 400 + i64::from(month <= 2), month, day)
}

#[cfg(test)]
mod tests {
    use super::{calendar, from_iso};

    #[test]
    fn converts_reference_dates() {
        assert_eq!(calendar(0.0), (2001, 1, 1, 0, 0, 0));
        assert_eq!(calendar(-172_800.0), (2000, 12, 30, 0, 0, 0));
        assert_eq!(calendar(283_996_800.0), (2010, 1, 1, 0, 0, 0));
        assert_eq!(calendar(3_600.0 + 61.0), (2001, 1, 1, 1, 1, 1));
    }

    #[test]
    fn parses_iso_dates_with_offsets() {
        assert_eq!(from_iso("2010-01-01T00:00:00+0000"), Some(283_996_800.0));
        assert_eq!(from_iso("2001-01-01T01:00:00+0100"), Some(0.0));
        assert_eq!(from_iso("2001-13-01T00:00:00Z"), None);
        assert_eq!(from_iso("yesterday"), None);
    }
}

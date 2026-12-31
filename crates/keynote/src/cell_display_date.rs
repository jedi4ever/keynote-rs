//! Dates by pattern, durations by unit and fractions, for [`crate::cell_display`].

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const DAYS: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];

/// `seconds` since 2001-01-01 (a Monday) shown by a Unicode date pattern: runs of `y M d
/// E a h H k K m s` letters, text in single quotes (`''` = a quote), anything else as is.
/// Names are English.
pub(crate) fn date(seconds: f64, pattern: &str) -> String {
    let (year, month, day, hour, minute, second) = crate::calendar(seconds);
    #[allow(clippy::cast_possible_truncation)] // whole days since 2001 fit i64
    let weekday = usize::try_from((seconds / 86_400.0).floor() as i64).map_or_else(
        |_| {
            let back = (-(seconds / 86_400.0).floor()) as i64 % 7;
            usize::try_from((7 - back) % 7).unwrap_or(0)
        },
        |d| d % 7,
    );
    let month_name = MONTHS[(month as usize).clamp(1, 12) - 1];
    let mut out = String::new();
    let chars: Vec<char> = pattern.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let letter = chars[i];
        let mut run = 1;
        while i + run < chars.len() && chars[i + run] == letter {
            run += 1;
        }
        if letter == '\'' {
            let (text, used) = quoted(&chars[i..]);
            out.push_str(&text);
            i += used;
            continue;
        }
        let number = |value: i64| format!("{value:0run$}");
        let hour12 = if hour % 12 == 0 { 12 } else { hour % 12 };
        let piece = match letter {
            'y' if run == 2 => format!("{:02}", year.rem_euclid(100)),
            'y' => number(year),
            'M' | 'L' => match run {
                1 | 2 => number(i64::from(month)),
                3 => month_name[..3].to_owned(),
                4 => month_name.to_owned(),
                _ => month_name[..1].to_owned(),
            },
            'd' => number(i64::from(day)),
            'E' | 'e' | 'c' if run >= 4 => DAYS[weekday].to_owned(),
            'E' | 'e' | 'c' => DAYS[weekday][..3].to_owned(),
            'a' => if hour < 12 { "AM" } else { "PM" }.to_owned(),
            'h' => number(i64::from(hour12)),
            'H' => number(i64::from(hour)),
            'k' => number(i64::from(if hour == 0 { 24 } else { hour })),
            'K' => number(i64::from(hour % 12)),
            'm' => number(i64::from(minute)),
            's' => number(i64::from(second)),
            other => std::iter::repeat_n(other, run).collect(),
        };
        out.push_str(&piece);
        i += run;
    }
    out
}

/// The text of a quoted run starting at `chars[0] == '\''` and how many chars it used.
fn quoted(chars: &[char]) -> (String, usize) {
    if chars.get(1) == Some(&'\'') {
        return ("'".into(), 2);
    }
    let mut text = String::new();
    let mut i = 1;
    while i < chars.len() {
        if chars[i] == '\'' {
            if chars.get(i + 1) == Some(&'\'') {
                text.push('\'');
                i += 2;
                continue;
            }
            return (text, i + 1);
        }
        text.push(chars[i]);
        i += 1;
    }
    (text, i)
}

/// A duration in the units from `largest` down to `smallest` (bits: 1 week, 2 day, 4
/// hour, 8 minute, 16 second), each with its letter: `82944h 0m 0s`.
pub(crate) fn duration(seconds: f64, (smallest, largest): (u32, u32)) -> String {
    const UNITS: [(u32, f64, &str); 5] = [
        (1, 604_800.0, "w"),
        (2, 86_400.0, "d"),
        (4, 3_600.0, "h"),
        (8, 60.0, "m"),
        (16, 1.0, "s"),
    ];
    let in_range: Vec<_> = UNITS
        .iter()
        .filter(|u| u.0 >= largest && u.0 <= smallest)
        .collect();
    let Some(last) = in_range.last() else {
        return format!("{seconds}s");
    };
    let mut left = (seconds.abs() / last.1).round() * last.1;
    let mut parts = Vec::new();
    for unit in &in_range {
        let count = (left / unit.1).floor();
        left -= count * unit.1;
        parts.push(format!("{count}{}", unit.2));
    }
    let sign = if seconds < 0.0 { "-" } else { "" };
    format!("{sign}{}", parts.join(" "))
}

/// `n` as a fraction: `accuracy` -1 to -3 = the nearest fraction with up to that many
/// denominator digits (reduced); a positive accuracy = that denominator (not reduced).
/// A whole part comes first (`2 1/3`); a zero fraction leaves the whole number.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss
)]
pub(crate) fn fraction(n: f64, accuracy: i32) -> String {
    let sign = if n < 0.0 { "-" } else { "" };
    let whole = n.abs().trunc();
    let part = n.abs() - whole;
    let (numerator, denominator) = if accuracy > 0 {
        (
            (part * f64::from(accuracy)).round() as u64,
            accuracy.unsigned_abs().into(),
        )
    } else {
        let limit = 10u64.pow(accuracy.unsigned_abs().clamp(1, 3)) - 1;
        let mut best = (0u64, 1u64);
        for den in 1..=limit {
            let num = (part * den as f64).round() as u64;
            if (part - num as f64 / den as f64).abs() < (part - best.0 as f64 / best.1 as f64).abs() - 1e-12 {
                best = (num, den);
            }
        }
        best
    };
    let (mut whole, mut numerator) = (whole as u64, numerator);
    if numerator == denominator {
        whole += 1;
        numerator = 0;
    }
    match (whole, numerator) {
        (w, 0) => format!("{sign}{w}"),
        (0, n) => format!("{sign}{n}/{denominator}"),
        (w, n) => format!("{sign}{w} {n}/{denominator}"),
    }
}

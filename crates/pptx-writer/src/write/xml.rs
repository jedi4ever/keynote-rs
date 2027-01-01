//! XML text: escaping, numbers in the ranges the schemas allow, namespaces.

/// XML declaration.
pub(crate) const HEAD: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n";

/// The three namespaces of every PresentationML part.
pub(crate) const NS: &str = concat!(
    "xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" ",
    "xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\" ",
    "xmlns:p=\"http://schemas.openxmlformats.org/presentationml/2006/main\""
);

/// Text or an attribute value escaped; characters XML 1.0 does not allow are dropped.
pub(crate) fn esc(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            '\t' | '\n' => out.push(c),
            c if u32::from(c) < 0x20 || c == '\u{fffe}' || c == '\u{ffff}' => {}
            c => out.push(c),
        }
    }
    out
}

/// `v` as a whole number within `lo..=hi`; not-a-number is `lo.max(0)` clamped.
pub(crate) fn whole(v: f64, lo: i64, hi: i64) -> i64 {
    if v.is_nan() {
        return 0.clamp(lo, hi);
    }
    crate::units::round(v).clamp(lo, hi)
}

/// A fraction as thousandths of a percent (1.0 = 100000), within `lo..=hi`.
pub(crate) fn pct(fraction: f64, lo: i64, hi: i64) -> i64 {
    whole(fraction * 100_000.0, lo, hi)
}

/// Degrees as 60,000ths of a degree, turned into 0..360.
pub(crate) fn angle(degrees: f64) -> i64 {
    let deg = if degrees.is_finite() {
        degrees.rem_euclid(360.0)
    } else {
        0.0
    };
    whole(deg * 60_000.0, 0, 21_599_999)
}

/// Points as hundredths of a point (font sizes: 1 to 4000 points).
pub(crate) fn font_size(points: f64) -> i64 {
    whole(points * 100.0, 100, 400_000)
}

/// An EMU length clamped to `lo..=hi`.
pub(crate) fn emu(v: crate::Emu, lo: i64, hi: i64) -> i64 {
    v.get().clamp(lo, hi)
}

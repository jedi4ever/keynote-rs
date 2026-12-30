//! CSS for a PostScript font name: `GillSans-BoldItalic` -> family `Gill Sans`, bold,
//! italic, with the PostScript name tried first (installed fonts match it on macOS).

use std::fmt::Write;

/// `font-family`, plus `font-weight` / `font-style` implied by the name's suffix.
pub(crate) fn font_css(postscript: &str) -> String {
    let (base, variant) = postscript.split_once('-').unwrap_or((postscript, ""));
    let family = spaced(base);
    let variant = variant.to_ascii_lowercase();
    let mut css = format!(
        "font-family:'{}','{}',{}{};",
        clean(postscript),
        clean(&family),
        metric_twins(&family),
        generic(&family)
    );
    let weights = [
        ("thin", 100),
        ("ultralight", 200),
        ("light", 300),
        ("medium", 500),
        ("semibold", 600),
        ("bold", 700),
        ("black", 900),
        ("heavy", 900),
    ];
    if let Some((_, weight)) = weights.iter().find(|(name, _)| variant.contains(name)) {
        let _ = write!(css, "font-weight:{weight};");
    }
    if variant.contains("italic") || variant.contains("oblique") {
        css.push_str("font-style:italic;");
    }
    css
}

/// `GillSans` -> `Gill Sans`, `HelveticaNeue` -> `Helvetica Neue`; `MT` / `PS` suffixes go.
fn spaced(base: &str) -> String {
    let base = base.trim_end_matches("MT").trim_end_matches("PS");
    let chars: Vec<char> = base.chars().collect();
    let mut out = String::new();
    for (i, c) in chars.iter().enumerate() {
        let after_lower = i > 0 && chars[i - 1].is_lowercase();
        let acronym_end =
            i > 0 && chars[i - 1].is_uppercase() && chars.get(i + 1).is_some_and(|n| n.is_lowercase());
        if c.is_uppercase() && (after_lower || acronym_end) {
            out.push(' ');
        }
        out.push(*c);
    }
    out
}

fn clean(name: &str) -> String {
    name.chars()
        .filter(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_'))
        .collect()
}

/// Free fonts with the same widths as common Mac fonts, tried before the generic family so
/// text wraps as in Keynote where the Mac font is missing (Linux, Windows).
fn metric_twins(family: &str) -> &'static str {
    let twins: [(&str, &str); 6] = [
        ("Helvetica", "'Arial','Liberation Sans','Arimo',"),
        ("Arial", "'Liberation Sans','Arimo',"),
        ("Gill Sans", "'Gill Sans MT','Lato',"),
        ("Times", "'Liberation Serif','Tinos',"),
        ("Courier", "'Liberation Mono','Cousine',"),
        ("Avenir", "'Nunito Sans','Lato',"),
    ];
    twins
        .iter()
        .find(|(name, _)| family.contains(name))
        .map_or("", |(_, css)| css)
}

fn generic(family: &str) -> &'static str {
    let serif = [
        "Times",
        "Georgia",
        "Baskerville",
        "Hoefler",
        "Palatino",
        "Garamond",
        "Didot",
        "Cochin",
        "Bodoni",
    ];
    let mono = ["Courier", "Menlo", "Monaco", "Mono"];
    if mono.iter().any(|m| family.contains(m)) {
        "monospace"
    } else if serif.iter().any(|s| family.contains(s)) {
        "serif"
    } else {
        "sans-serif"
    }
}

#[cfg(test)]
mod tests {
    use super::font_css;

    #[test]
    fn splits_postscript_names() {
        assert_eq!(
            font_css("GillSans-BoldItalic"),
            "font-family:'GillSans-BoldItalic','Gill Sans','Gill Sans MT','Lato',sans-serif;font-weight:700;font-style:italic;"
        );
        assert_eq!(
            font_css("HelveticaNeue"),
            "font-family:'HelveticaNeue','Helvetica Neue','Arial','Liberation Sans','Arimo',sans-serif;"
        );
        assert_eq!(
            font_css("TimesNewRomanPSMT"),
            "font-family:'TimesNewRomanPSMT','Times New Roman','Liberation Serif','Tinos',serif;"
        );
        assert_eq!(
            font_css("Helvetica-Light"),
            "font-family:'Helvetica-Light','Helvetica','Arial','Liberation Sans','Arimo',sans-serif;font-weight:300;"
        );
    }
}

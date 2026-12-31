//! CSS for a PostScript font name: `GillSans-BoldItalic` -> family `Gill Sans`, with the
//! PostScript name tried first (installed fonts match it on macOS), then free fonts of the
//! same widths; and the line height Keynote uses for the family.

/// `font-family` for a PostScript name (weight and slant: [`crate::font_face`]). Before the
/// generic family comes `kn Scripts` (`script_fonts.css`): system fonts for Arabic, Hebrew,
/// Devanagari, Hangul and CJK characters the deck's font lacks.
pub(crate) fn font_css(postscript: &str) -> String {
    let (base, _) = postscript.split_once('-').unwrap_or((postscript, ""));
    let family = spaced(base);
    format!(
        "font-family:'{}','{}',{}{}'kn Scripts',{};",
        clean(postscript),
        clean(&family),
        fallback_face(&family, postscript),
        metric_twins(&family),
        generic(&family)
    )
}

/// Our own `@font-face` fallbacks (`fonts.css`): free fonts with Keynote's line metrics.
fn fallback_face(family: &str, postscript: &str) -> &'static str {
    match (family, crate::font_face::name_weight(postscript)) {
        ("Helvetica Neue", Some(500)) => "'kn Helvetica Neue Medium',",
        ("Helvetica Neue", _) => "'kn Helvetica Neue',",
        _ => "",
    }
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
            "font-family:'GillSans-BoldItalic','Gill Sans','Gill Sans MT','Lato','kn Scripts',sans-serif;"
        );
        assert_eq!(
            font_css("HelveticaNeue"),
            "font-family:'HelveticaNeue','Helvetica Neue','kn Helvetica Neue','Arial','Liberation Sans','Arimo','kn Scripts',sans-serif;"
        );
        assert_eq!(
            font_css("HelveticaNeue-Medium"),
            "font-family:'HelveticaNeue-Medium','Helvetica Neue','kn Helvetica Neue Medium','Arial','Liberation Sans','Arimo','kn Scripts',sans-serif;"
        );
        assert_eq!(
            font_css("HelveticaNeue-BoldItalic"),
            "font-family:'HelveticaNeue-BoldItalic','Helvetica Neue','kn Helvetica Neue','Arial','Liberation Sans','Arimo','kn Scripts',sans-serif;"
        );
        assert_eq!(
            font_css("TimesNewRomanPSMT"),
            "font-family:'TimesNewRomanPSMT','Times New Roman','Liberation Serif','Tinos','kn Scripts',serif;"
        );
        assert_eq!(
            font_css("Helvetica-Light"),
            "font-family:'Helvetica-Light','Helvetica','Arial','Liberation Sans','Arimo','kn Scripts',sans-serif;"
        );
    }
}

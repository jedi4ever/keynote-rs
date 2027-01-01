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
        "font-family:{}'{}','{}',{}{}{}'kn Scripts',{};",
        line_face(&family),
        clean(postscript),
        clean(&family),
        fallback_face(&family, postscript),
        metric_twins(&family),
        crate::font_kind::shape_twins(postscript),
        crate::font_kind::generic(postscript)
    )
}

/// Our face of Helvetica, whose stored line (1 em) is shorter than Keynote draws it
/// (1.15 em): named before the font itself, so its line is Keynote's everywhere. (Times
/// and Courier store 1 em too, but no slide was better for the same treatment.)
fn line_face(family: &str) -> &'static str {
    match family {
        "Helvetica" => "'kn Helvetica',",
        _ => "",
    }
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
    let twins: [(&str, &str); 8] = [
        ("Helvetica", "'Arial','Liberation Sans','Arimo',"),
        ("Arial", "'Liberation Sans','Arimo',"),
        ("Gill Sans", "'Gill Sans MT','Lato',"),
        ("Times", "'Liberation Serif','Tinos',"),
        ("Courier", "'Liberation Mono','Cousine',"),
        ("Avenir", "'Nunito Sans','Lato',"),
        // Book Antiqua is a close copy of Palatino (same design and widths).
        (
            "Palatino",
            "'Palatino Linotype','Book Antiqua','TeX Gyre Pagella','P052',",
        ),
        (
            "Antiqua",
            "'Palatino Linotype','Palatino','TeX Gyre Pagella','P052',",
        ),
    ];
    twins
        .iter()
        .find(|(name, _)| family.contains(name))
        .map_or("", |(_, css)| css)
}

#[cfg(test)]
mod tests {
    use super::font_css;

    /// A serif face missing on the reader's machine falls back to a serif (downloaded
    /// decks: a deck set in Book Antiqua showed as sans-serif), a condensed one to narrow faces.
    #[test]
    fn a_missing_face_falls_back_by_its_kind() {
        assert!(font_css("BookAntiqua").ends_with(",'P052','kn Scripts',serif;"));
        assert!(font_css("FiraCode-Regular").ends_with("'kn Scripts',monospace;"));
        let condensed = font_css("DINCondensed-Bold");
        assert!(condensed.contains("'Arial Narrow'") && condensed.ends_with(",sans-serif;"));
    }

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
    }

    /// Helvetica stores lines 1 em tall; Keynote draws them 1.15 em apart. Our face of it
    /// carries that line (`fonts.css`) and comes before the font itself.
    #[test]
    fn helvetica_gets_keynotes_line_height() {
        assert_eq!(
            font_css("Helvetica-Light"),
            "font-family:'kn Helvetica','Helvetica-Light','Helvetica','Arial','Liberation Sans','Arimo','kn Scripts',sans-serif;"
        );
        assert!(font_css("Times-Roman").starts_with("font-family:'Times-Roman',"));
        assert!(font_css("Courier-Bold").starts_with("font-family:'Courier-Bold',"));
        // The newer namesakes store their own, taller lines.
        assert!(font_css("TimesNewRomanPSMT").starts_with("font-family:'TimesNewRomanPSMT',"));
        assert!(font_css("CourierNewPSMT").starts_with("font-family:'CourierNewPSMT',"));
        assert!(font_css("HelveticaNeue").starts_with("font-family:'HelveticaNeue',"));
        let faces = include_str!("fonts.css");
        let lines: Vec<&str> = faces
            .lines()
            .filter(|l| l.starts_with("@font-face{font-family:'kn Helvetica';"))
            .collect();
        assert!(lines.len() >= 4, "regular, bold, italic, bold italic");
        let metrics = "ascent-override:92%;descent-override:23%;line-gap-override:0%";
        assert!(lines.iter().all(|l| l.contains(metrics)));
    }
}

//! Weight, slant and width of a face from its PostScript name and the style's bold and
//! italic flags: `HelveticaNeue-Medium` -> `font-weight:500`, `Futura-CondensedExtraBold`
//! -> `font-weight:800;font-stretch:condensed`. Facts in `docs/format/fonts.md`.

use std::fmt::Write as _;

/// Weight words in PostScript style names and their CSS weights; longer words that
/// contain a shorter one (`semibold`, `ultralight`) come first.
const WEIGHTS: [(&str, u16); 17] = [
    ("hairline", 100),
    ("thin", 100),
    ("ultralight", 200),
    ("extralight", 200),
    ("semilight", 350),
    ("light", 300),
    ("medium", 500),
    ("demibold", 600),
    ("semibold", 600),
    ("extrabold", 800),
    ("ultrabold", 800),
    ("extrablack", 900),
    ("ultrablack", 900),
    ("bold", 700),
    ("heavy", 800),
    ("black", 900),
    ("fat", 900),
];

/// Width words, anywhere in the name (`ArialNarrow`, `HelveticaNeue-CondensedBold`).
const STRETCHES: [(&str, &str); 6] = [
    ("extracondensed", "extra-condensed"),
    ("compressed", "extra-condensed"),
    ("condensed", "condensed"),
    ("narrow", "semi-condensed"),
    ("extended", "expanded"),
    ("expanded", "expanded"),
];

/// The weight a PostScript name implies: a weight word after the `-`, or `W1`..`W9`
/// (Hiragino: `HiraKakuProN-W6`).
pub(crate) fn name_weight(postscript: &str) -> Option<u16> {
    let variant = postscript.split_once('-')?.1.to_ascii_lowercase();
    if let Some(digit) = variant.strip_prefix('w').and_then(|d| d.parse::<u16>().ok()) {
        return (1..=9).contains(&digit).then_some(digit * 100);
    }
    WEIGHTS
        .iter()
        .find(|(word, _)| variant.contains(word))
        .map(|(_, weight)| *weight)
}

fn name_italic(postscript: &str) -> bool {
    let variant = postscript
        .split_once('-')
        .map_or("", |v| v.1)
        .to_ascii_lowercase();
    variant.contains("italic") || variant.contains("oblique") || variant.ends_with("it")
}

fn name_stretch(postscript: &str) -> Option<&'static str> {
    let name = postscript.to_ascii_lowercase();
    STRETCHES
        .iter()
        .find(|(word, _)| name.contains(word))
        .map(|(_, css)| *css)
}

/// `font-weight`, `font-style` and `font-stretch` of a run. The face named wins: a bold
/// flag makes a lighter face bold (700), a cleared flag never makes `-Medium` regular.
pub(crate) fn face_css(font: Option<&str>, bold: Option<bool>, italic: Option<bool>) -> String {
    let named = font.and_then(name_weight);
    let weight = match bold {
        Some(true) => Some(named.unwrap_or(400).max(700)),
        Some(false) => Some(named.unwrap_or(400)),
        None => named,
    };
    let mut css = String::new();
    if let Some(weight) = weight {
        let _ = write!(css, "font-weight:{weight};");
    }
    if italic == Some(true) || font.is_some_and(name_italic) {
        css.push_str("font-style:italic;");
    }
    if let Some(stretch) = font.and_then(name_stretch) {
        let _ = write!(css, "font-stretch:{stretch};");
    }
    css
}

#[cfg(test)]
mod tests {
    use super::face_css;

    fn named(font: &str) -> String {
        face_css(Some(font), None, None)
    }

    #[test]
    fn weights_from_names() {
        assert_eq!(named("HelveticaNeue-Medium"), "font-weight:500;");
        assert_eq!(named("HelveticaNeue-UltraLight"), "font-weight:200;");
        assert_eq!(named("HelveticaNeue-Thin"), "font-weight:100;");
        assert_eq!(named("Helvetica-Light"), "font-weight:300;");
        assert_eq!(named("GillSans-SemiBold"), "font-weight:600;");
        assert_eq!(
            named("Futura-CondensedExtraBold"),
            "font-weight:800;font-stretch:condensed;"
        );
        assert_eq!(named("Avenir-Heavy"), "font-weight:800;");
        assert_eq!(named("Avenir-Black"), "font-weight:900;");
        assert_eq!(named("Optima-ExtraBlack"), "font-weight:900;");
        assert_eq!(named("HiraKakuProN-W6"), "font-weight:600;");
        assert_eq!(named("HelveticaNeue"), "");
        assert_eq!(named("TimesNewRomanPSMT"), "");
    }

    #[test]
    fn slant_and_width_from_names() {
        assert_eq!(named("Helvetica-Oblique"), "font-style:italic;");
        assert_eq!(named("MyriadPro-BoldIt"), "font-weight:700;font-style:italic;");
        assert_eq!(
            named("GillSans-LightItalic"),
            "font-weight:300;font-style:italic;"
        );
        assert_eq!(named("ArialNarrow"), "font-stretch:semi-condensed;");
        assert_eq!(
            named("HelveticaNeue-CondensedBlack"),
            "font-weight:900;font-stretch:condensed;"
        );
    }

    #[test]
    fn flags_never_lighten_a_named_face() {
        let css = face_css;
        assert_eq!(
            css(Some("HelveticaNeue-Medium"), Some(false), None),
            "font-weight:500;"
        );
        assert_eq!(
            css(Some("HelveticaNeue-Bold"), Some(true), None),
            "font-weight:700;"
        );
        assert_eq!(css(Some("Helvetica-Light"), Some(true), None), "font-weight:700;");
        assert_eq!(
            css(Some("HelveticaNeue"), Some(true), Some(true)),
            "font-weight:700;font-style:italic;"
        );
        assert_eq!(
            css(Some("Helvetica-Oblique"), None, Some(false)),
            "font-style:italic;"
        );
        assert_eq!(css(None, Some(false), None), "font-weight:400;");
        assert_eq!(css(None, None, None), "");
    }
}

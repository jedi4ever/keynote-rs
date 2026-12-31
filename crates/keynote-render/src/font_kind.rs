//! The kind of a face from its name alone, for the end of the `font-family` chain when the
//! deck's font is not installed: serif faces fall back to serif, monospaced to monospace,
//! handwriting to cursive, others to sans-serif; condensed and rounded faces first try
//! common faces of that kind (named only: no font is shipped).

/// Words in a family or PostScript name, lower case, that mark a monospaced face.
const MONO: &[&str] = &[
    "mono",
    "courier",
    "menlo",
    "monaco",
    "consol",
    "code",
    "pragmata",
    "inconsolata",
    "terminal",
    "fixedsys",
    "ricty",
    "andale",
];

/// Words that mark a sans-serif face whatever else the name holds (`Century Gothic`).
const SANS: &[&str] = &["sans", "gothic", "grotesk", "grotesque"];

/// Words that mark a face with serifs.
const SERIF: &[&str] = &[
    "serif",
    "times",
    "georgia",
    "baskerville",
    "hoefler",
    "palatino",
    "garamond",
    "didot",
    "cochin",
    "bodoni",
    "antiqua",
    "charter",
    "merriweather",
    "bookman",
    "century",
    "caslon",
    "bembo",
    "minion",
    "cambria",
    "constantia",
    "sabon",
    "goudy",
    "perpetua",
    "rockwell",
    "clarendon",
    "slab",
    "copperplate",
    "trajan",
    "mincho",
    "hiramin",
    "songti",
    "athelas",
    "iowan",
    "plantin",
    "utopia",
    "lora",
    "crimson",
    "playfair",
    "spectral",
    "literata",
    "kepler",
    "typewriter",
    "lucidabright",
    "lucida bright",
    "schoolbook",
];

/// Words that mark handwriting and brush faces.
const CURSIVE: &[&str] = &[
    "script",
    "handwrit",
    "brush",
    "chalk",
    "marker",
    "comic",
    "zapfino",
    "snell",
    "noteworthy",
    "chancery",
    "savoye",
];

/// The generic family for `name` (a family or PostScript name).
pub(crate) fn generic(name: &str) -> &'static str {
    let lower = name.to_ascii_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| lower.contains(w));
    if has(MONO) {
        "monospace"
    } else if has(SANS) {
        "sans-serif"
    } else if has(SERIF) {
        "serif"
    } else if has(CURSIVE) {
        "cursive"
    } else {
        "sans-serif"
    }
}

/// Common faces of the same width or shape, tried before the generic family: narrow sans
/// faces for a condensed name, rounded ones for a rounded name.
pub(crate) fn shape_twins(name: &str) -> &'static str {
    let lower = name.to_ascii_lowercase();
    if generic(name) != "sans-serif" {
        return "";
    }
    if ["condensed", "narrow", "compressed"]
        .iter()
        .any(|w| lower.contains(w))
    {
        "'Arial Narrow','Liberation Sans Narrow','Roboto Condensed','DejaVu Sans Condensed',"
    } else if lower.contains("round") {
        "'Arial Rounded MT Bold','Nunito','Varela Round','M PLUS Rounded 1c',"
    } else {
        ""
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn faces_fall_back_by_their_kind() {
        for serif in [
            "BookAntiqua",
            "Book Antiqua",
            "Charter-Roman",
            "HoeflerText-Regular",
            "Merriweather-Regular",
            "CenturySchoolbook",
            "PTSerif-Regular",
            "AmericanTypewriter",
        ] {
            assert_eq!(generic(serif), "serif", "{serif}");
        }
        for mono in [
            "FiraCode-Regular",
            "PragmataPro",
            "Consolas",
            "SFMono-Medium",
            "Menlo-Regular",
        ] {
            assert_eq!(generic(mono), "monospace", "{mono}");
        }
        for sans in [
            "HelveticaNeue",
            "PTSans-Regular",
            "SourceSansPro-Regular",
            "Avenir-Roman",
            "OpenSans",
            "GillSans",
            "NotoSansSerif",
        ] {
            assert_eq!(generic(sans), "sans-serif", "{sans}");
        }
        assert_eq!(generic("ChalkboardSE-Regular"), "cursive");
        assert_eq!(generic("SnellRoundhand"), "cursive");
    }

    #[test]
    fn condensed_and_rounded_names_try_faces_of_that_shape() {
        assert!(shape_twins("DINCondensed-Bold").starts_with("'Arial Narrow'"));
        assert!(shape_twins("ArialRoundedMTBold").starts_with("'Arial Rounded MT Bold'"));
        assert_eq!(shape_twins("HelveticaNeue"), "");
        assert_eq!(shape_twins("SnellRoundhand"), "", "a script face stays cursive");
    }
}

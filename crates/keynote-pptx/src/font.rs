//! Fonts: Keynote stores PostScript names (`HelveticaNeue-LightItalic`); PowerPoint wants
//! a family name and bold/italic flags.

/// A font as PowerPoint names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Face {
    /// Family, with weights PowerPoint has no flag for kept in the name
    /// (`Helvetica Neue Light`).
    pub(crate) family: String,
    pub(crate) bold: bool,
    pub(crate) italic: bool,
}

/// Weights and widths kept in the family name (their fonts are separate families on
/// Windows and in most font menus).
const NAMED_FACES: &[&str] = &[
    "UltraLight",
    "Thin",
    "Light",
    "Medium",
    "Semibold",
    "SemiBold",
    "Condensed",
    "Black",
    "Heavy",
];

/// `HelveticaNeue-LightItalic` becomes `Helvetica Neue Light`, italic; `Arial-BoldMT`
/// becomes `Arial`, bold; a name without a face part is split at its capitals.
pub(crate) fn face(postscript: &str) -> Face {
    let (base, style) = postscript.split_once('-').unwrap_or((postscript, ""));
    let base = base.strip_suffix("MT").unwrap_or(base);
    let base = base.strip_suffix("PS").unwrap_or(base);
    let style = style.trim_end_matches("MT");
    let mut family = spaced(base);
    let italic = style.contains("Italic") || style.contains("Oblique");
    let bold = style.contains("Bold") && !style.contains("SemiBold") && !style.contains("Semibold")
        || style.contains("Black")
        || style.contains("Heavy");
    for named in NAMED_FACES.iter().filter(|n| style.contains(**n)) {
        if matches!(*named, "Black" | "Heavy") || family.contains(named) {
            continue;
        }
        family.push(' ');
        family.push_str(named);
    }
    Face { family, bold, italic }
}

/// `HelveticaNeue` becomes `Helvetica Neue`; `PTSans` stays `PT Sans`; names with spaces
/// stay as they are.
fn spaced(name: &str) -> String {
    if name.contains(' ') {
        return name.to_owned();
    }
    let chars: Vec<char> = name.chars().collect();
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

#[cfg(test)]
mod tests {
    use super::*;

    fn f(name: &str) -> (String, bool, bool) {
        let face = face(name);
        (face.family, face.bold, face.italic)
    }

    #[test]
    fn postscript_names_become_families_and_flags() {
        assert_eq!(
            f("HelveticaNeue-LightItalic"),
            ("Helvetica Neue Light".into(), false, true)
        );
        assert_eq!(f("HelveticaNeue-Bold"), ("Helvetica Neue".into(), true, false));
        assert_eq!(f("Arial-BoldItalicMT"), ("Arial".into(), true, true));
        assert_eq!(f("TimesNewRomanPSMT"), ("Times New Roman".into(), false, false));
        assert_eq!(f("GillSans"), ("Gill Sans".into(), false, false));
        assert_eq!(f("PTSans-Regular"), ("PT Sans".into(), false, false));
        assert_eq!(f("Avenir-Medium"), ("Avenir Medium".into(), false, false));
        assert_eq!(f("Avenir-Black"), ("Avenir".into(), true, false));
        assert_eq!(
            f("Futura-CondensedMedium"),
            ("Futura Medium Condensed".into(), false, false)
        );
        assert_eq!(f("Comic Sans MS"), ("Comic Sans MS".into(), false, false));
    }
}

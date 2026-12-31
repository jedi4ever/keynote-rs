//! Character and paragraph properties read from a Keynote 2-5 style chain.

use crate::apxl_styles::{lookup, number};
use crate::xml_tree::Element;
use crate::{Alignment, CharStyle, Color};

/// A Keynote 2-5 `sf:color`: calibrated or device RGB (`r g b`), grey (`w`) or device CMYK
/// (`c m y k`, 68 colours in the `themes.key` decks of the public corpus; converted with
/// the naive `(1 - ink)(1 - black)`, inferred). Alpha `a`. The `custom-space-color` child
/// some colours carry (ICC components) is not read: the attributes are Keynote's own
/// device-space version of the same colour.
pub(crate) fn color(value: &Element) -> Option<Color> {
    let channel = |key: &str| value.attribute(key).and_then(|v| v.parse::<f64>().ok());
    let alpha = channel("a").unwrap_or(1.0);
    if let Some(white) = channel("w") {
        return Some(Color::new(white, white, white, alpha));
    }
    if let (Some(c), Some(m), Some(y), Some(k)) = (channel("c"), channel("m"), channel("y"), channel("k")) {
        let ink = |v: f64| (1.0 - v.clamp(0.0, 1.0)) * (1.0 - k.clamp(0.0, 1.0));
        return Some(Color::new(ink(c), ink(m), ink(y), alpha));
    }
    Some(Color::new(channel("r")?, channel("g")?, channel("b")?, alpha))
}

/// The character properties of `chain` (nearest first: span style chain, then paragraph
/// style chain).
pub(crate) fn char_style(chain: &[&Element]) -> CharStyle {
    CharStyle {
        font: lookup(chain, "fontName", |v| v.attribute("string").map(str::to_owned)),
        size: lookup(chain, "fontSize", number),
        bold: lookup(chain, "bold", number).map(|v| v != 0.0),
        italic: lookup(chain, "italic", number).map(|v| v != 0.0),
        color: lookup(chain, "fontColor", color),
        effects: crate::apxl_char_effects::effects(chain),
    }
}

pub(crate) fn alignment(chain: &[&Element]) -> Option<Alignment> {
    let value = lookup(chain, "alignment", number)?;
    // Stored as small integers.
    #[allow(clippy::cast_possible_truncation)]
    let alignment = match value.round() as i64 {
        0 => Alignment::Left,
        1 => Alignment::Right,
        2 => Alignment::Center,
        3 => Alignment::Justified,
        _ => Alignment::Natural,
    };
    Some(alignment)
}

/// A drawable's opacity (`sf:style` -> graphic style, `opacity` property, inherited), `None`
/// when unset or 1.
pub(crate) fn drawable_opacity<'a>(
    styles: &crate::apxl_styles::Styles<'a>,
    drawable: &'a Element,
) -> Option<f64> {
    let style = styles.resolve(drawable.child("style")?.elements().next()?);
    let chain = styles.chain(style.attribute("ID"), None);
    let value = lookup(&chain, "opacity", number)?.clamp(0.0, 1.0);
    (value < 0.999).then_some(value)
}

//! Colours on the page (ADR 0035). sRGB colours are `rgba(...)` as always. A Display P3
//! colour is written twice where CSS allows it: first its sRGB version (converted and
//! clipped, what every browser shows), then `color(display-p3 r g b / a)`, which a browser
//! that knows the syntax takes instead and shows in full on a wide-gamut screen. SVG
//! attributes hold one value, so there the P3 form stands alone (every current browser
//! reads it).

use std::fmt::Write as _;

use keynote::{Color, ColorSpace};

/// The sRGB version of `c` as `rgba(r,g,b,a)` with 0-255 channels.
pub(crate) fn rgba(c: &Color) -> String {
    let c = c.to_srgb();
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let byte = |v: f64| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!(
        "rgba({},{},{},{})",
        byte(c.red),
        byte(c.green),
        byte(c.blue),
        c.alpha.clamp(0.0, 1.0)
    )
}

/// `c` in its own space: `color(display-p3 ...)` for a P3 colour, else [`rgba`].
pub(crate) fn exact(c: &Color) -> String {
    match c.space {
        ColorSpace::Srgb => rgba(c),
        ColorSpace::DisplayP3 => {
            let v = |v: f64| v.clamp(0.0, 1.0);
            format!(
                "color(display-p3 {:.4} {:.4} {:.4} / {})",
                v(c.red),
                v(c.green),
                v(c.blue),
                v(c.alpha)
            )
        }
    }
}

/// The CSS value for an SVG paint attribute (`fill`, `stroke`, `stop-color`).
pub(crate) fn svg(c: &Color) -> String {
    exact(c)
}

/// How a colour is written: [`rgba`] or [`exact`].
pub(crate) type Paint<'a> = &'a dyn Fn(&Color) -> String;

/// `property:VALUE;` with `value` built from the sRGB versions of `colors`, followed by a
/// second declaration built from their exact forms when any of them is not sRGB.
pub(crate) fn declarations(property: &str, colors: &[&Color], value: &dyn Fn(Paint<'_>) -> String) -> String {
    let mut out = format!("{property}:{};", value(&rgba));
    if colors.iter().any(|c| c.space != ColorSpace::Srgb) {
        let _ = write!(out, "{property}:{};", value(&exact));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn srgb_colours_are_written_once_and_p3_colours_twice() {
        let red = Color::new(1.0, 0.0, 0.0, 0.5);
        assert_eq!(
            declarations("color", &[&red], &|f| f(&red)),
            "color:rgba(255,0,0,0.5);"
        );
        let p3 = Color {
            space: ColorSpace::DisplayP3,
            ..red
        };
        assert_eq!(
            declarations("color", &[&p3], &|f| f(&p3)),
            "color:rgba(255,0,0,0.5);color:color(display-p3 1.0000 0.0000 0.0000 / 0.5);"
        );
        assert_eq!(svg(&red), "rgba(255,0,0,0.5)");
        assert_eq!(svg(&p3), "color(display-p3 1.0000 0.0000 0.0000 / 0.5)");
    }
}

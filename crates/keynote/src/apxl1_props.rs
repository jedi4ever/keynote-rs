//! Keynote 1 style attributes (facts: `docs/format/apxl1.md`): colours (`g1` grey, `r g b`
//! or `r g b a`), `content` text attributes, `fill-style`, stroke and `dash-style`,
//! `shadow-style`. An object's attribute or `styles` child wins over the same one in its
//! prototype (the master's `prototype-drawables`, then the theme's).

use crate::xml_tree::Element;
use crate::{Alignment, CharStyle, Color, Fill, GradientKind, PictureScale, Shadow, ShadowKind, Stroke};

/// `g<level>` (grey), `r g b` or `r g b a`, each 0 to 1.
pub(crate) fn color(text: &str) -> Option<Color> {
    let text = text.trim();
    if let Some(level) = text.strip_prefix('g') {
        let white = level.parse::<f64>().ok().filter(|v| v.is_finite())?;
        return Some(Color {
            red: white,
            green: white,
            blue: white,
            alpha: 1.0,
            space: crate::ColorSpace::Srgb,
        });
    }
    let parts: Vec<f64> = text
        .split_whitespace()
        .map(str::parse)
        .collect::<Result<_, _>>()
        .ok()?;
    match parts.as_slice() {
        [red, green, blue] => Some(Color {
            red: *red,
            green: *green,
            blue: *blue,
            alpha: 1.0,
            space: crate::ColorSpace::Srgb,
        }),
        [red, green, blue, alpha] => Some(Color {
            red: *red,
            green: *green,
            blue: *blue,
            alpha: *alpha,
            space: crate::ColorSpace::Srgb,
        }),
        _ => None,
    }
}

/// An element and its prototypes, nearest first: attributes and `styles` children are
/// looked up in that order.
#[derive(Clone)]
pub(crate) struct Chain<'a>(pub Vec<&'a Element>);

impl<'a> Chain<'a> {
    pub(crate) fn attribute(&self, name: &str) -> Option<&'a str> {
        self.0.iter().find_map(|e| e.attribute(name))
    }

    pub(crate) fn number(&self, name: &str) -> Option<f64> {
        self.attribute(name)?.parse().ok().filter(|v: &f64| v.is_finite())
    }

    /// The first `styles/<name>` along the chain.
    pub(crate) fn style(&self, name: &str) -> Option<&'a Element> {
        self.0.iter().find_map(|e| e.child("styles")?.child(name))
    }

    /// `opacity` when below 1.
    pub(crate) fn opacity(&self) -> Option<f64> {
        let value = self.number("opacity")?.clamp(0.0, 1.0);
        (value < 0.999).then_some(value)
    }

    /// The `fill-style`, `None` for `fill-type="none"` or one we cannot read.
    pub(crate) fn fill(&self) -> Option<Fill> {
        fill(self.style("fill-style")?)
    }

    /// `stroke-color` and `stroke-width`, drawn unless the `dash-style` pattern is `none`.
    pub(crate) fn stroke(&self) -> Option<Stroke> {
        let pattern = self.style("dash-style").and_then(|d| d.attribute("pattern"));
        if pattern != Some("solid") {
            return None;
        }
        let width = self.number("stroke-width")?;
        (width > 0.0).then_some(Stroke {
            color: color(self.attribute("stroke-color")?)?,
            width,
            dashes: Vec::new(),
            round: false,
            start: None,
            end: None,
        })
    }

    /// `shadow-style` (`offset`, `angle` degrees, `radius`, `opacity`, `color`, black when
    /// unset), `None` at opacity 0.
    pub(crate) fn shadow(&self) -> Option<Shadow> {
        let style = self.style("shadow-style")?;
        let number = |key: &str| style.attribute(key).and_then(|v| v.parse::<f64>().ok());
        let opacity = number("opacity").unwrap_or(0.0).clamp(0.0, 1.0);
        if opacity <= 0.0 {
            return None;
        }
        let mut shade = style.attribute("color").map_or(Some(BLACK), color)?;
        shade.alpha *= opacity;
        let (offset, angle) = (
            number("offset").unwrap_or(0.0),
            number("angle").unwrap_or(0.0).to_radians(),
        );
        Some(Shadow {
            color: shade,
            dx: offset * angle.cos(),
            dy: offset * angle.sin(),
            blur: number("radius").unwrap_or(0.0),
            kind: ShadowKind::Drop,
        })
    }
}

const BLACK: Color = Color {
    red: 0.0,
    green: 0.0,
    blue: 0.0,
    alpha: 1.0,
    space: crate::ColorSpace::Srgb,
};

/// A `fill-style` (or `background-fill-style`): `fill-type` `color` (`fill-color`),
/// `gradient` (`start-color`, `end-color`, `gradient-angle` degrees), `image`
/// (`image-data`, `image-scale` `tile` or `scale-to-fit`); `none` and others give `None`.
pub(crate) fn fill(style: &Element) -> Option<Fill> {
    match style.attribute("fill-type")? {
        "color" => color(style.attribute("fill-color")?).map(Fill::Color),
        "gradient" => {
            let gradient = style.child("gradient").unwrap_or(style);
            let start = color(gradient.attribute("start-color")?)?;
            let end = color(gradient.attribute("end-color")?)?;
            let degrees = gradient
                .attribute("gradient-angle")
                .and_then(|a| a.parse::<f64>().ok());
            Some(Fill::Gradient {
                kind: GradientKind::Linear,
                stops: vec![(0.0, start), (1.0, end)],
                angle: degrees.unwrap_or(0.0).to_radians(),
            })
        }
        "image" => {
            let scale = match style.attribute("image-scale")? {
                "tile" => PictureScale::Tile,
                // libetonyek prints `style:repeat: stretch` for it.
                "scale-to-fit" => PictureScale::Stretch,
                _ => return None,
            };
            Some(Fill::Image {
                entry: Some(style.attribute("image-data")?.to_owned()),
                tile: scale == PictureScale::Tile,
                scale,
                size: None,
                asset: None,
                tint: None,
            })
        }
        _ => None,
    }
}

/// `font-name`, `font-size`, `font-color` of `content`-like elements, nearest first.
pub(crate) fn char_style(chain: &Chain<'_>) -> CharStyle {
    CharStyle {
        font: chain.attribute("font-name").map(str::to_owned),
        size: chain.number("font-size").filter(|s| *s > 0.0),
        bold: None,
        italic: None,
        color: chain.attribute("font-color").and_then(color),
        effects: crate::TextEffects::default(),
    }
}

/// `paragraph-alignment`: `left`, `center`, `right`, `justified`.
pub(crate) fn alignment(chain: &Chain<'_>) -> Option<Alignment> {
    match chain.attribute("paragraph-alignment")? {
        "left" => Some(Alignment::Left),
        "center" => Some(Alignment::Center),
        "right" => Some(Alignment::Right),
        "justified" => Some(Alignment::Justified),
        _ => None,
    }
}

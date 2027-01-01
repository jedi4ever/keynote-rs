//! Fill and stroke of a Keynote 2-5 drawable's graphic style (facts: `docs/format/apxl.md`,
//! "Shapes"): `fill` holds `sf:color`, `sf:angle-gradient` (`sf:angle` radians, stops with
//! `sf:fraction`), `sf:textured-fill` (`sf:technique` natural, stretch, tile, fill, fit;
//! `sf:image-ref`) or `sf:null`; `stroke` holds `sf:stroke` (`sf:width`, `sf:color`,
//! `sf:pattern sf:type` empty, solid, pattern).

use crate::apxl_drawables::Context;
use crate::apxl_styles::lookup;
use crate::xml_tree::Element;
use crate::{Fill, GradientKind, PictureScale, Stroke};

pub(crate) struct Paint {
    pub fill: Option<Fill>,
    pub stroke: Option<Stroke>,
    pub shadow: Option<crate::Shadow>,
    /// Reflection (`reflection` -> `sf:reflect sf:opacity`; `sf:null` = none).
    pub reflection: Option<crate::Reflection>,
}

/// `sf:shadow` (`sf:angle` degrees, `sf:offset`, `sf:radius`, `sf:opacity`, `sf:disabled`,
/// `sf:color`), `None` when disabled or null.
fn shadow(value: &Element) -> Option<crate::Shadow> {
    if value.name != "shadow"
        || value.attribute("disabled") == Some("true")
        || value.attribute("is-null") == Some("true")
    {
        return None;
    }
    let number = |key: &str, default: f64| {
        value
            .attribute(key)
            .and_then(|v| v.parse().ok())
            .unwrap_or(default)
    };
    let mut color = value.child("color").and_then(crate::apxl_style_props::color)?;
    color.alpha *= number("opacity", 1.0_f64).clamp(0.0, 1.0);
    let angle = number("angle", 0.0).to_radians();
    let offset = number("offset", 0.0);
    Some(crate::Shadow {
        color,
        dx: offset * angle.cos(),
        dy: offset * angle.sin(),
        blur: number("radius", 0.0),
        kind: crate::ShadowKind::Drop,
    })
}

/// A `fill` property value (also a table cell's fill).
pub(crate) fn fill(context: &Context<'_, '_>, value: &Element) -> Option<Fill> {
    let value = context.styles.resolve(value);
    match value.name.as_str() {
        "color" => crate::apxl_style_props::color(value).map(Fill::Color),
        "angle-gradient" | "transform-gradient" => {
            let stops = value
                .find("stops")?
                .elements()
                .filter_map(|s| {
                    let fraction = s.attribute("fraction")?.parse().ok()?;
                    Some((fraction, crate::apxl_style_props::color(s.child("color")?)?))
                })
                .collect();
            let angle = value
                .attribute("angle")
                .and_then(|a| a.parse().ok())
                .unwrap_or(0.0);
            let kind = if value.attribute("type") == Some("radial") {
                GradientKind::Radial
            } else {
                GradientKind::Linear
            };
            Some(Fill::Gradient { kind, stops, angle })
        }
        "textured-fill" => {
            let scale = match value.attribute("technique") {
                Some("natural") => PictureScale::Original,
                Some("stretch") => PictureScale::Stretch,
                Some("tile") => PictureScale::Tile,
                Some("fit") => PictureScale::Fit,
                _ => PictureScale::Fill,
            };
            // `sf:image-ref`, `sf:image` or (slide styles) `sf:filtered-image`.
            let entry = crate::apxl_media::data_path(value, context.ids);
            let size = value.find("size").and_then(|s| {
                crate::Size::checked(s.attribute("w")?.parse().ok()?, s.attribute("h")?.parse().ok()?)
            });
            Some(Fill::Image {
                entry,
                tile: scale == PictureScale::Tile,
                scale,
                size: size.filter(|_| scale == PictureScale::Original),
                asset: None,
                tint: None,
            })
        }
        _ => None,
    }
}

pub(crate) fn stroke(value: &Element) -> Option<Stroke> {
    let pattern = value
        .child("pattern")
        .and_then(|p| p.attribute("type"))
        .unwrap_or("solid");
    if pattern == "empty" {
        return None;
    }
    let width = value
        .attribute("width")
        .and_then(|w| w.parse().ok())
        .unwrap_or(1.0);
    let color = crate::apxl_style_props::color(value.child("color")?)?;
    (width > 0.0).then(|| Stroke {
        color,
        width,
        dashes: Vec::new(),
        round: value.attribute("cap") == Some("round"),
        start: None,
        end: None,
    })
}

/// The fill and stroke of `drawable` (its `sf:style` graphic style and parents).
pub(crate) fn paint(context: &Context<'_, '_>, drawable: &Element) -> Paint {
    let Some(style) = drawable
        .child("style")
        .and_then(|s| s.elements().next())
        .map(|s| context.styles.resolve(s))
    else {
        return Paint {
            fill: None,
            stroke: None,
            shadow: None,
            reflection: None,
        };
    };
    let chain = context.styles.chain(style.attribute("ID"), None);
    let chain = if chain.is_empty() { vec![style] } else { chain };
    Paint {
        fill: lookup(&chain, "fill", |v| Some(fill(context, v))).flatten(),
        stroke: lookup(&chain, "stroke", |v| Some(stroke(context.styles.resolve(v))))
            .flatten()
            .map(|mut line| {
                let mark = |name| {
                    lookup(&chain, name, |v| {
                        Some(crate::iwa_line_end::apxl_line_end(context.styles.resolve(v)))
                    })
                    .flatten()
                };
                (line.end, line.start) = (mark("headLineEnd"), mark("tailLineEnd"));
                line
            }),
        shadow: lookup(&chain, "shadow", |v| Some(shadow(context.styles.resolve(v)))).flatten(),
        reflection: lookup(&chain, "reflection", |v| {
            Some(reflection(context.styles.resolve(v)))
        })
        .flatten(),
    }
}

/// `sf:reflect sf:opacity` (Keynote 4-5 theme picture styles store 0.5); `sf:null` is none.
fn reflection(value: &Element) -> Option<crate::Reflection> {
    let opacity: f64 = (value.name == "reflect")
        .then(|| value.attribute("opacity")?.parse().ok())
        .flatten()?;
    let opacity = opacity.clamp(0.0, 1.0);
    (opacity > 0.0).then_some(crate::Reflection { opacity })
}

/// A drawable's `sf:locked="true"` (Arrange > Lock).
pub(crate) fn locked(drawable: &Element) -> bool {
    drawable.attribute("locked") == Some("true")
}

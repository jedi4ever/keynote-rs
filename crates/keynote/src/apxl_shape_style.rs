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
}

fn fill(context: &Context<'_, '_>, value: &Element) -> Option<Fill> {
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
            let image = value
                .child("image-ref")
                .map(|r| context.styles.resolve(r))
                .or_else(|| value.child("image"));
            let entry = image.and_then(|i| crate::apxl_media::data_path(i, context.ids));
            Some(Fill::Image {
                entry,
                tile: scale == PictureScale::Tile,
                scale,
                size: None,
            })
        }
        _ => None,
    }
}

fn stroke(value: &Element) -> Option<Stroke> {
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
        };
    };
    let chain = context.styles.chain(style.attribute("ID"), None);
    let chain = if chain.is_empty() { vec![style] } else { chain };
    Paint {
        fill: lookup(&chain, "fill", |v| Some(fill(context, v))).flatten(),
        stroke: lookup(&chain, "stroke", |v| Some(stroke(context.styles.resolve(v)))).flatten(),
    }
}

//! Keynote 6+ fills and slide backgrounds (facts: `docs/format/keynote-iwa.md`, "Fills").

use iwork_core::protobuf::Message;
use iwork_core::ObjectStore;

use crate::iwa_media::DataMap;
use crate::{Color, Fill, GradientKind, Size};

const SLIDE_STYLE_TYPE: u32 = 9;
const SLIDE_STYLE_FIELD: u32 = 1;
const SLIDE_MASTER_FIELD: u32 = 17;
const MAX_PARENTS: usize = 32;

/// A colour `{1: model, 3: r, 4: g, 5: b, 6: a, 12: space}` (floats); space 2 = Display P3,
/// kept as stored (ADR 0035). Every colour of the public corpus has model 1 (RGB).
pub(crate) fn color(message: &Message<'_>) -> Option<Color> {
    let channel = |field: u32| message.float(field).map(f64::from);
    let space = if message.varint(12) == Some(2) {
        crate::ColorSpace::DisplayP3
    } else {
        crate::ColorSpace::Srgb
    };
    Some(Color {
        red: channel(3)?,
        green: channel(4)?,
        blue: channel(5)?,
        alpha: channel(6).unwrap_or(1.0),
        space,
    })
}

/// A fill `{1: colour | 2: gradient | 3: image}`. Gradient: 1 kind (0 linear, 1 radial),
/// 2 stops {1 colour, 2 position}, 5 {2 angle}. Image: 2 technique (2 = tile), 3 tint,
/// 4 size, 6 data id.
/// Grey of Keynote's default theme picture fill (dir 9 `shapes-move.key`, `shape-style.key`:
/// a 50% `#009bfd` tint shows as (46, 124, 172)).
const THEME_GREY: f64 = 0.36;

pub(crate) fn fill(message: &Message<'_>, data: &DataMap) -> Option<Fill> {
    if let Some(c) = message.message(1) {
        return color(&c).map(Fill::Color);
    }
    if let Some(g) = message.message(2) {
        let kind = if g.varint(1) == Some(1) {
            GradientKind::Radial
        } else {
            GradientKind::Linear
        };
        let stops = g
            .repeated_messages(2)
            .filter_map(|s| Some((f64::from(s.float(2).unwrap_or(0.0)), color(&s.message(1)?)?)))
            .collect();
        let angle = g.message(5).and_then(|a| a.float(2)).map_or(0.0, f64::from);
        return Some(Fill::Gradient { kind, stops, angle });
    }
    let image = message.message(3)?;
    let entry = data.entry(&image, 6);
    // A picture that is not in the file is a theme asset: Keynote's default one is a neutral
    // grey texture (about 0.36), shown with the tint colour (field 3) laid over it.
    // A named theme picture with a measured colour (`theme_assets`) is drawn in that colour.
    if entry.is_none() {
        let known = data
            .asset(&image, 6)
            .and_then(|a| crate::theme_assets::stand_in(&a));
        // The stand-ins are sRGB values, so the tint is mixed in sRGB.
        if let Some(tint) = image.message(3).and_then(|c| color(&c)).map(|c| c.to_srgb()) {
            let a = tint.alpha.clamp(0.0, 1.0);
            let grey = crate::Color::new(THEME_GREY, THEME_GREY, THEME_GREY, 1.0);
            let mix = |over: f64, under: f64| a * over + (1.0 - a) * under;
            let tinted = |under: crate::Color| {
                let (r, g, b) = (under.red, under.green, under.blue);
                crate::Color::new(mix(tint.red, r), mix(tint.green, g), mix(tint.blue, b), 1.0)
            };
            return Some(known.map_or_else(|| Fill::Color(tinted(grey)), |fill| fill.recoloured(&tinted)));
        }
        if known.is_some() {
            return known;
        }
    }
    let size = image
        .message(4)
        .and_then(|s| Size::checked(f64::from(s.float(1)?), f64::from(s.float(2)?)));
    let scale = match image.varint(2) {
        Some(0) => crate::PictureScale::Original,
        Some(1) => crate::PictureScale::Stretch,
        Some(2) => crate::PictureScale::Tile,
        Some(4) => crate::PictureScale::Fit,
        _ => crate::PictureScale::Fill,
    };
    let tint = image
        .message(3)
        .and_then(|c| color(&c))
        .filter(|c| entry.is_some() && c.alpha > 0.0);
    let asset = if entry.is_none() {
        data.asset(&image, 6)
    } else {
        None
    };
    Some(Fill::Image {
        entry,
        tile: scale == crate::PictureScale::Tile,
        scale,
        size,
        asset,
        tint,
    })
}

/// The fill of a slide style or its parents (style field 1 -> field 3).
fn style_fill(store: &ObjectStore, style: Option<u64>, data: &DataMap) -> Option<Fill> {
    let mut next = style;
    for _ in 0..MAX_PARENTS {
        let message = store
            .get(next?)
            .filter(|o| o.type_id() == Some(SLIDE_STYLE_TYPE))?
            .message(0)?;
        let own = message.message(11).and_then(|p| p.message(1));
        // An empty fill is "no fill": Keynote shows the slide black, not the parent's fill.
        if own.as_ref().is_some_and(|f| f.fields().is_empty()) {
            return Some(Fill::Color(crate::Color {
                alpha: 1.0,
                ..crate::Color::default()
            }));
        }
        if let Some(fill) = own.and_then(|f| fill(&f, data)) {
            return Some(fill);
        }
        next = message
            .message(1)
            .and_then(|b| b.message(3))
            .and_then(|r| r.varint(1));
    }
    None
}

/// A slide's background: its slide style (field 1), else its master's.
pub(crate) fn background(store: &ObjectStore, slide: &Message<'_>, data: &DataMap) -> Option<Fill> {
    let reference = |m: &Message<'_>, field: u32| m.message(field).and_then(|r| r.varint(1));
    style_fill(store, reference(slide, SLIDE_STYLE_FIELD), data).or_else(|| {
        let master = store.get(reference(slide, SLIDE_MASTER_FIELD)?)?.message(0)?;
        style_fill(store, reference(&master, SLIDE_STYLE_FIELD), data)
    })
}

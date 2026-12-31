//! Keynote 2-5 text box layout (facts: `docs/format/apxl.md`, "Text box layout"; ADR 0045).
//!
//! A text frame (`sf:text` / `key:text`, the parent of the `text-storage`) names its layout
//! style in `sf:layoutstyle` (Keynote 4-5, an `ID`), or the text body holds `sf:layout
//! sf:style` (Keynote 2-3, an ident); the drawable's own style may add one in its
//! `layoutStyle` property. Layout styles (`sf:layoutstyle`) hold `verticalAlignment` (0 top,
//! 1 middle, 2 bottom), `padding` (points), `shrinkTextToFit`, `columns`, and `verticalText`
//! (never set in any public deck, not read).

use crate::apxl_styles::{lookup, number, Styles};
use crate::xml_tree::Element;
use crate::{Columns, TextLayout, VerticalAlign};

/// The layout of the text storage `storage` in text frame `frame` (when there is one),
/// inside the drawable `drawable` (the nearest element with a `style`); `None` when no
/// layout style in reach stores any of the values.
pub(crate) fn layout<'a>(
    styles: &Styles<'a>,
    text: Option<(&'a Element, &'a Element)>,
    drawable: Option<&'a Element>,
) -> Option<TextLayout> {
    let sheet = text
        .and_then(|(_, storage)| storage.child("stylesheet-ref"))
        .and_then(|r| r.attribute("IDREF"))
        .and_then(|id| styles.sheet(id));
    let own = text.and_then(|(frame, storage)| {
        frame.attribute("layoutstyle").or_else(|| {
            let body = storage.child("text-body")?;
            body.child("layout")?.attribute("style")
        })
    });
    let mut chain = own.map(|name| styles.named(name, sheet)).unwrap_or_default();
    if let Some(style) = drawable
        .and_then(|d| d.child("style"))
        .and_then(|s| s.elements().next())
    {
        let style = styles.resolve(style);
        let drawable_chain = styles.chain(style.attribute("ID"), sheet);
        let named = lookup(&drawable_chain, "layoutStyle", |value| {
            Some(styles.resolve(value).attribute("ID")?.to_owned())
        });
        // Keynote 2 placeholder styles hold `verticalAlignment` themselves (`layoutStyle`
        // is null there).
        chain.extend(drawable_chain);
        if let Some(id) = named {
            chain.extend(styles.chain(Some(&id), sheet));
        }
    }
    let vertical = lookup(&chain, "verticalAlignment", number);
    let shrink = lookup(&chain, "shrinkTextToFit", number);
    let insets = lookup(&chain, "padding", |value| padding(styles.resolve(value)));
    let columns = lookup(&chain, "columns", |value| Some(columns(styles.resolve(value))));
    if vertical.is_none() && shrink.is_none() && insets.is_none() && columns.is_none() {
        return None;
    }
    // Stored as small integers.
    #[allow(clippy::cast_possible_truncation)]
    let vertical_code = vertical.map(|v| v.round() as i64);
    Some(TextLayout {
        vertical: match vertical_code {
            Some(1) => VerticalAlign::Middle,
            Some(2) => VerticalAlign::Bottom,
            _ => VerticalAlign::Top,
        },
        shrink_to_fit: shrink.is_some_and(|v| v != 0.0),
        insets,
        columns: columns.flatten(),
    })
}

/// `sf:padding` `top left bottom right` as left, top, right, bottom.
fn padding(value: &Element) -> Option<[f64; 4]> {
    let side = |name: &str| {
        let v = value.attribute(name)?.parse::<f64>().ok()?;
        v.is_finite().then_some(v)
    };
    Some([side("left")?, side("top")?, side("right")?, side("bottom")?])
}

/// `sf:columns` with `sf:equal-columns="true"` and two or more `sf:column` children: the
/// gap is the first column's `sf:spacing` (a fraction of the width, like `sf:width`).
fn columns(value: &Element) -> Option<Columns> {
    if value.attribute("equal-columns") != Some("true") {
        return None;
    }
    let all: Vec<&Element> = value.elements().filter(|c| c.name == "column").collect();
    let count = u32::try_from(all.len()).ok().filter(|n| (2..=64).contains(n))?;
    let gap = all[0]
        .attribute("spacing")
        .and_then(|v| v.parse::<f64>().ok())
        .filter(|v| v.is_finite())
        .map_or(0.0, |v| v.clamp(0.0, 1.0));
    Some(Columns { count, gap })
}

//! Keynote 2-5 slide backgrounds (facts: `docs/format/apxl.md`, "Themes and masters"): a
//! slide's `key:style-ref` names its `sf:slide-style`, whose `fill` property (inherited
//! through `sf:parent-ident` from the master's slide style) paints the slide.

use crate::apxl_drawables::Context;
use crate::apxl_styles::lookup;
use crate::xml_tree::Element;
use crate::Fill;

/// The slide's background: its slide style's fill, else its master's. A stored `sf:null`
/// fill means no background.
pub(crate) fn background(context: &Context<'_, '_>) -> Option<Fill> {
    let own = style_fill(context, context.slide);
    let Stored(fill) = own.or_else(|| style_fill(context, context.master?))?;
    fill
}

/// A fill a slide style stores: `Stored(None)` for `sf:null` or a fill we cannot read.
struct Stored(Option<Fill>);

/// The fill `holder`'s slide style stores, `None` when it stores none.
fn style_fill(context: &Context<'_, '_>, holder: &Element) -> Option<Stored> {
    let id = holder.child("style-ref")?.attribute("IDREF")?;
    let chain = context.styles.chain(Some(id), None);
    lookup(&chain, "fill", |value| {
        Some(Stored(crate::apxl_shape_style::fill(context, value)))
    })
}

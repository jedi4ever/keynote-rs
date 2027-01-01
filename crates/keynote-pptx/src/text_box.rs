//! Text boxes: frame, insets, vertical alignment, columns, turn and opacity; boxes Keynote
//! grows with their text get an estimated size (`text_height`).

use keynote::{Alignment, TextBlock, VerticalAlign};
use pptx_writer::{Anchor, Autofit, Insets, Item, Shape, TextBody, Transform};

use crate::context::Context;
use crate::paragraph::paragraphs;
use crate::text_height::{estimate, shrink_scale};
use crate::units::{emu, opacity};

/// Keynote's size for text that stores none.
const DEFAULT_SIZE: f64 = 24.0;

/// A text box, painted with `grown`'s fill and line when a shape of height 0 grows with it
/// (`keynote-render` `html_grown_box`). Boxes without a frame or text show nothing.
pub(crate) fn text_box(block: &TextBlock, grown: Option<&keynote::Shape>, cx: &mut Context) -> Option<Item> {
    let frame = block.frame?;
    if block.styled.is_empty() && grown.is_none() {
        return None;
    }
    let layout = block.layout.unwrap_or_default();
    let fade = opacity(block.opacity);
    let paras = paragraphs(&block.styled, DEFAULT_SIZE, fade, cx);
    let [left, top, right, bottom] =
        layout
            .insets
            .unwrap_or([0.0; 4])
            .map(|v| if v.is_finite() { v.max(0.0) } else { 0.0 });
    let (mut x, mut y, mut width, mut height) = (frame.x, frame.y, frame.width, frame.height);
    let mut autofit = Autofit::None;
    if width <= 0.0 {
        // A box of width 0 grows from its point by its alignment, up to the slide's width,
        // and wraps there (the renderer's rule).
        width = cx.size.width;
        match block.styled.first().and_then(|p| p.alignment) {
            Some(Alignment::Center) => x -= width / 2.0,
            Some(Alignment::Right) => x -= width,
            _ => {}
        }
        autofit = Autofit::Shape;
    }
    let needed = estimate(&paras, Some(width - left - right)) + top + bottom;
    if height <= 0.0 {
        // It grows around its stored top by vertical alignment: down, both ways, up.
        height = needed;
        y -= match layout.vertical {
            VerticalAlign::Top => 0.0,
            VerticalAlign::Middle => height / 2.0,
            VerticalAlign::Bottom => height,
        };
        autofit = Autofit::Shape;
    } else if block.layout.is_none() && needed > height {
        // Keynote 1-5 boxes without a stored layout: the frame is a minimum, text grows below.
        height = needed;
        autofit = Autofit::Shape;
    }
    let mut font_scale = 1.0;
    if layout.shrink_to_fit && autofit == Autofit::None {
        // PowerPoint shrinks only when the text is edited: the scale is stored.
        autofit = Autofit::Shrink;
        font_scale = shrink_scale(&paras, width - left - right, height - top - bottom);
    }
    let anchor = match layout.vertical {
        VerticalAlign::Top => Anchor::Top,
        VerticalAlign::Middle => Anchor::Middle,
        VerticalAlign::Bottom => Anchor::Bottom,
    };
    let mut body = TextBody::new()
        .insets(Insets::new(emu(left), emu(top), emu(right), emu(bottom)))
        .anchor(anchor)
        .autofit(autofit)
        .font_scale(font_scale);
    body.paragraphs = paras;
    if let Some(columns) = layout.columns.filter(|c| c.count > 1) {
        body = body.columns(columns.count, emu(columns.gap * (width - left - right)));
    }
    // Keynote turns counter-clockwise, DrawingML clockwise.
    let transform = Transform::new(emu(x), emu(y), emu(width), emu(height)).rotated(-block.rotation);
    let mut shape = Shape::text_box(transform, body);
    if let Some(paint) = grown {
        if let Some(fill) = &paint.fill {
            shape.fill = crate::paint::fill(fill, width, height, cx);
        }
        shape.line = paint.stroke.as_ref().map(crate::paint::line);
        shape.text_box = false;
    }
    Some(Item::Shape(shape))
}

/// Whether shape `i` grows with the text box drawn next: it has no height, a fill or a
/// line, and the next layer is a text box with the same left edge, top and width (the
/// renderer's `grown_paint`).
pub(crate) fn grows_with(shape: &keynote::Shape, next: Option<&TextBlock>) -> bool {
    let Some(frame) = next.and_then(|b| b.frame) else {
        return false;
    };
    let s = shape.frame;
    let same = |a: f64, b: f64| (a - b).abs() < 0.01;
    s.height == 0.0
        && s.width > 0.0
        && same(s.x, frame.x)
        && same(s.y, frame.y)
        && same(s.width, frame.width)
        && (shape.fill.is_some() || shape.stroke.is_some())
}

#[cfg(test)]
#[path = "text_box_tests.rs"]
mod tests;

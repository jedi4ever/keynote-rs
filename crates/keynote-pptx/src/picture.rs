//! Pictures: the visible part (crop), opacity, Instant Alpha outline as the picture's
//! shape, shadow, reflection, alternative text; TIFF and PDF pictures as PNG.

use keynote::{Media, MediaKind, PathOp};
use pptx_writer::{Geometry, Item, Path, Picture};

use crate::context::Context;
use crate::shadow::{reflection, shadow};
use crate::units::{media_transform, opacity};
use crate::Loss;

/// A picture or movie.
pub(crate) fn media(m: &Media, cx: &mut Context) -> Option<Item> {
    match m.kind {
        MediaKind::Movie => crate::movie::movie(m, cx),
        MediaKind::Image => picture(m, cx),
    }
}

fn picture(m: &Media, cx: &mut Context) -> Option<Item> {
    let (frame, visible) = (m.frame?, m.visible_frame()?);
    let Some(entry) = m.entry.as_deref() else {
        cx.left_out.add(Loss::MissingPicture, 1);
        return None;
    };
    let image = cx.image(entry)?;
    let mut out = Picture::new(media_transform(m, &visible), image).opacity(opacity(m.opacity));
    if m.crop.is_some() && m.mask_turn.abs() > 0.01 {
        cx.left_out.add(Loss::MaskTurn, 1);
    }
    if let Some(c) = m.crop.filter(|_| frame.width > 0.0 && frame.height > 0.0) {
        let (w, h) = (frame.width, frame.height);
        out = out.crop(
            c.x / w,
            c.y / h,
            1.0 - (c.x + c.width) / w,
            1.0 - (c.y + c.height) / h,
        );
    }
    if let Some(outline) = &m.cutout {
        // The outline is relative to the frame's top left; the picture's box is the
        // visible part.
        let (dx, dy) = (frame.x - visible.x, frame.y - visible.y);
        let mut path = Path::new(visible.width, visible.height);
        for op in crate::winding::even_odd(outline) {
            path = match op {
                PathOp::Move(x, y) => path.move_to(x + dx, y + dy),
                PathOp::Line(x, y) => path.line_to(x + dx, y + dy),
                PathOp::Curve(ax, ay, bx, by, x, y) => {
                    path.cubic_to(ax + dx, ay + dy, bx + dx, by + dy, x + dx, y + dy)
                }
                PathOp::Close => path.close(),
            };
        }
        if !path.ops.is_empty() {
            out = out.geometry(Geometry::Path(path));
        }
    }
    out.shadow = m.shadow.as_ref().map(|s| shadow(s, cx));
    out.reflection = m.reflection.map(|r| reflection(r, visible.height));
    out.description.clone_from(&m.info.description);
    Some(Item::Picture(out))
}

#[cfg(test)]
#[path = "picture_tests.rs"]
mod tests;

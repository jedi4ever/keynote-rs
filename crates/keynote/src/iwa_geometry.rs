//! Frames of Keynote 6+ drawables (facts: `docs/format/keynote-iwa.md`).

use iwork_core::protobuf::Message;

use crate::{Frame, Size};

/// A drawable's frame from its geometry message: `{1: position {1: x, 2: y}, 2: size
/// {1: width, 2: height}}`, floats in points.
pub(crate) fn frame(geometry: &Message<'_>) -> Option<Frame> {
    let position = geometry.message(1)?;
    let size = geometry.message(2)?;
    let size = Size::checked(f64::from(size.float(1)?), f64::from(size.float(2)?))?;
    Frame::checked(f64::from(position.float(1)?), f64::from(position.float(2)?), size)
}

/// Text shapes (2011), placeholders (7) and comments (2014): field 1 is the shape, whose
/// field 1 is the drawable, whose field 1 is the geometry. Geometry field 3 flags say which
/// stored sizes hold (1 the width, 2 the height); one that does not is the text's own (0
/// here), and the position is then the point the text is aligned around.
pub(crate) fn shape_frame(message: &Message<'_>) -> Option<Frame> {
    let geometry = message.message(1)?.message(1)?.message(1)?;
    let mut frame = frame(&geometry)?;
    if let Some(flags) = geometry.varint(3) {
        if flags & 1 == 0 {
            frame.width = 0.0;
        }
        if flags & 2 == 0 {
            frame.height = 0.0;
        }
    }
    Some(frame)
}

/// Tables (6000): field 1 is the drawable, whose field 1 is the geometry.
pub(crate) fn drawable_frame(message: &Message<'_>) -> Option<Frame> {
    frame(&message.message(1)?.message(1)?)
}

/// `frame` moved by `(dx, dy)` (group offsets).
pub(crate) fn shifted(frame: crate::Frame, (dx, dy): (f64, f64)) -> crate::Frame {
    crate::Frame {
        x: frame.x + dx,
        y: frame.y + dy,
        ..frame
    }
}

/// Whether a drawable is flipped horizontally (geometry field 3, flag 4) and its angle in
/// degrees counter-clockwise (field 4): pictures and movies, as for shapes.
pub(crate) fn drawable_turn(message: &Message<'_>) -> (bool, f64) {
    let geometry = message.message(1).and_then(|d| d.message(1));
    let flipped = geometry.as_ref().and_then(|g| g.varint(3));
    let degrees = geometry.as_ref().and_then(|g| g.float(4)).map_or(0.0, f64::from);
    (
        flipped.is_some_and(|f| f & 4 != 0),
        if degrees.is_finite() { degrees } else { 0.0 },
    )
}

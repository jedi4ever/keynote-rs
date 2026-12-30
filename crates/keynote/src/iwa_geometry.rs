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
/// field 1 is the drawable, whose field 1 is the geometry.
pub(crate) fn shape_frame(message: &Message<'_>) -> Option<Frame> {
    frame(&message.message(1)?.message(1)?.message(1)?)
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

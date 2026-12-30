//! Placing shape paths on the slide: scale into the frame, flip, turn.

use iwork_core::protobuf::Message;

use crate::{Frame, PathOp};

/// `path` (natural size `size`) scaled into `frame`, flipped as stored, then turned by
/// `degrees` (counter-clockwise on screen) about the frame's centre.
pub(crate) fn place(
    path: &[PathOp],
    size: (f64, f64),
    frame: &Frame,
    flip: (bool, bool),
    degrees: f64,
) -> Vec<PathOp> {
    let sx = if size.0 > 0.0 { frame.width / size.0 } else { 1.0 };
    let sy = if size.1 > 0.0 { frame.height / size.1 } else { 1.0 };
    let (sin, cos) = degrees.to_radians().sin_cos();
    let (cx, cy) = (frame.x + frame.width / 2.0, frame.y + frame.height / 2.0);
    let map = |x: f64, y: f64| {
        let x = if flip.0 { size.0 - x } else { x };
        let y = if flip.1 { size.1 - y } else { y };
        let (dx, dy) = (frame.x + x * sx - cx, frame.y + y * sy - cy);
        (cx + dx * cos + dy * sin, cy - dx * sin + dy * cos)
    };
    path.iter()
        .map(|op| match *op {
            PathOp::Move(x, y) => {
                let (x, y) = map(x, y);
                PathOp::Move(x, y)
            }
            PathOp::Line(x, y) => {
                let (x, y) = map(x, y);
                PathOp::Line(x, y)
            }
            PathOp::Curve(x1, y1, x2, y2, x, y) => {
                let ((x1, y1), (x2, y2), (x, y)) = (map(x1, y1), map(x2, y2), map(x, y));
                PathOp::Curve(x1, y1, x2, y2, x, y)
            }
            PathOp::Close => PathOp::Close,
        })
        .collect()
}

/// A group's flip and turn about its centre, in slide coordinates.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Turn {
    centre: (f64, f64),
    flip: bool,
    degrees: f64,
}

impl Turn {
    /// The turn of the drawable `message` (field 1 -> 1 geometry: 3 flags, 4 angle) placed at
    /// `frame`; `None` when it neither flips nor turns.
    pub(crate) fn of(message: &Message<'_>, frame: &Frame) -> Option<Self> {
        let geometry = message.message(1)?.message(1)?;
        let flip = geometry.varint(3).is_some_and(|f| f & 4 != 0);
        let degrees = geometry.float(4).map_or(0.0, f64::from);
        (flip || degrees.abs() > 1e-9).then_some(Self {
            centre: (frame.x + frame.width / 2.0, frame.y + frame.height / 2.0),
            flip,
            degrees,
        })
    }

    /// A turn about `centre`: mirrored left to right and/or top to bottom, then turned by
    /// `degrees`; `None` when it does nothing. A top-to-bottom flip is a left-to-right flip
    /// turned half way round.
    pub(crate) fn new(centre: (f64, f64), flip: (bool, bool), degrees: f64) -> Option<Self> {
        let degrees = if flip.1 { degrees + 180.0 } else { degrees };
        let flip = flip.0 ^ flip.1;
        (flip || degrees.rem_euclid(360.0).abs() > 1e-9).then_some(Self {
            centre,
            flip,
            degrees,
        })
    }

    /// `path` flipped and turned like the group.
    pub(crate) fn apply(&self, path: &[PathOp]) -> Vec<PathOp> {
        let (cx, cy) = self.centre;
        let (sin, cos) = self.degrees.to_radians().sin_cos();
        let map = |x: f64, y: f64| {
            let dx = if self.flip { cx - x } else { x - cx };
            let dy = y - cy;
            (cx + dx * cos + dy * sin, cy - dx * sin + dy * cos)
        };
        path.iter()
            .map(|op| match *op {
                PathOp::Move(x, y) => {
                    let (x, y) = map(x, y);
                    PathOp::Move(x, y)
                }
                PathOp::Line(x, y) => {
                    let (x, y) = map(x, y);
                    PathOp::Line(x, y)
                }
                PathOp::Curve(ax, ay, bx, by, x, y) => {
                    let ((ax, ay), (bx, by), (x, y)) = (map(ax, ay), map(bx, by), map(x, y));
                    PathOp::Curve(ax, ay, bx, by, x, y)
                }
                PathOp::Close => PathOp::Close,
            })
            .collect()
    }
}

//! Where a masked picture's visible box and the picture inside it sit when either is
//! turned. Keynote 6+ stores the mask in the picture's own, unturned space with an angle of
//! its own; Keynote 2-5 store it on the slide, again with its own angle (brought into the
//! same form by [`local_mask`]).

use crate::{Frame, Media};

/// `(x, y)` turned by `degrees` counter-clockwise as seen on the slide (y points down).
fn turned((x, y): (f64, f64), degrees: f64) -> (f64, f64) {
    let (sin, cos) = degrees.to_radians().sin_cos();
    (x * cos + y * sin, y * cos - x * sin)
}

fn centre(frame: Frame) -> (f64, f64) {
    (frame.x + frame.width / 2.0, frame.y + frame.height / 2.0)
}

fn straight(degrees: f64) -> bool {
    let turn = (degrees % 360.0).abs();
    turn < 0.01 || 360.0 - turn < 0.01
}

/// `degrees` brought into -180..180.
pub(crate) fn signed(degrees: f64) -> f64 {
    if !degrees.is_finite() {
        return 0.0;
    }
    let turn = (degrees + 180.0).rem_euclid(360.0) - 180.0;
    if straight(turn) {
        0.0
    } else {
        turn
    }
}

/// A mask stored on the slide (`mask`, turned by `mask_angle` about its centre) as the crop
/// in the unturned space of a picture at `frame` turned by `angle`, and the mask's own turn.
pub(crate) fn local_mask(frame: Frame, angle: f64, mask: Frame, mask_angle: f64) -> (Frame, f64) {
    if straight(angle) && straight(mask_angle) {
        let crop = Frame {
            x: mask.x - frame.x,
            y: mask.y - frame.y,
            ..mask
        };
        return (crop, 0.0);
    }
    let (picture, visible) = (centre(frame), centre(mask));
    let (dx, dy) = turned((visible.0 - picture.0, visible.1 - picture.1), -angle);
    let crop = Frame {
        x: frame.width / 2.0 + dx - mask.width / 2.0,
        y: frame.height / 2.0 + dy - mask.height / 2.0,
        ..mask
    };
    (crop, signed(mask_angle - angle))
}

impl Media {
    /// The visible part on the slide before its turn ([`Media::visible_turn`], about its own
    /// centre): the mask, carried along by the picture's turn, else the frame.
    #[must_use]
    pub fn visible_frame(&self) -> Option<Frame> {
        let frame = self.frame?;
        let Some(crop) = self.crop else {
            return Some(frame);
        };
        if straight(self.rotation) {
            return Some(Frame {
                x: frame.x + crop.x,
                y: frame.y + crop.y,
                ..crop
            });
        }
        let (picture, mask) = (centre(frame), centre(crop));
        let from_centre = (mask.0 - frame.width / 2.0, mask.1 - frame.height / 2.0);
        let (dx, dy) = turned(from_centre, self.rotation);
        Some(Frame {
            x: picture.0 + dx - crop.width / 2.0,
            y: picture.1 + dy - crop.height / 2.0,
            ..crop
        })
    }

    /// The turn of the visible box in degrees counter-clockwise: the picture's, and behind
    /// a mask the mask's own on top.
    #[must_use]
    pub fn visible_turn(&self) -> f64 {
        if self.crop.is_some() {
            self.rotation + self.mask_turn
        } else {
            self.rotation
        }
    }

    /// The picture's top left from the visible box's top left, in the box's own turned
    /// space; the picture is turned back by the mask's turn about its centre there.
    #[must_use]
    pub fn picture_in_visible(&self) -> Option<(f64, f64)> {
        let (frame, visible) = (self.frame?, self.visible_frame()?);
        let Some(crop) = self
            .crop
            .filter(|_| !straight(self.rotation) || !straight(self.mask_turn))
        else {
            return Some((frame.x - visible.x, frame.y - visible.y));
        };
        let mask = centre(crop);
        let from_mask = (frame.width / 2.0 - mask.0, frame.height / 2.0 - mask.1);
        let (dx, dy) = turned(from_mask, -self.mask_turn);
        Some((
            crop.width / 2.0 + dx - frame.width / 2.0,
            crop.height / 2.0 + dy - frame.height / 2.0,
        ))
    }
}

/// Keynote 2-5 store a turned geometry's position as the top left of its TURNED outline
/// (the box around it on the slide), not of the unturned box: the picture's and the mask's
/// unturned frames about their real centres. Seen on masked pictures only (a second own
/// set: one slide in eleven deck versions 6.3 % -> 0.5 %).
pub(crate) fn on_slide(frame: Frame, angle: f64, mask: Frame, mask_angle: f64) -> (Frame, Frame) {
    if straight(angle) && straight(mask_angle) {
        return (frame, mask);
    }
    let placed = |f: Frame, a: f64| {
        let (s, c) = a.to_radians().sin_cos();
        let wide = f.width * c.abs() + f.height * s.abs();
        let high = f.width * s.abs() + f.height * c.abs();
        Frame {
            x: f.x + (wide - f.width) / 2.0,
            y: f.y + (high - f.height) / 2.0,
            ..f
        }
    };
    (placed(frame, angle), placed(mask, mask_angle))
}

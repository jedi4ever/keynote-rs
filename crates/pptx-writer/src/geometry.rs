//! Outlines of shapes, and the effects drawn around them.

use crate::{Color, Emu};

/// The outline of a shape or of the visible part of a picture.
#[derive(Debug, Clone, Default, PartialEq)]
pub enum Geometry {
    /// The whole box.
    #[default]
    Rect,
    /// The ellipse inside the box.
    Ellipse,
    /// A path, scaled from its own coordinate box to the object's box.
    Path(Path),
}

/// A path in its own coordinate box (`width` x `height`, origin top left, y downwards),
/// stretched to the box of the object it outlines. Sub-paths (each started by
/// [`Path::move_to`]) are filled together by the non-zero rule: a sub-path inside another
/// is a hole when it runs the other way round (as ONLYOFFICE draws it; whether PowerPoint
/// uses the same rule is not verified).
#[derive(Debug, Clone, PartialEq)]
pub struct Path {
    /// Width of the coordinate box.
    pub width: f64,
    /// Height of the coordinate box.
    pub height: f64,
    /// The steps, in order.
    pub ops: Vec<PathOp>,
}

/// One step of a [`Path`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PathOp {
    /// Starts a sub-path at (x, y).
    MoveTo(f64, f64),
    /// A straight line to (x, y).
    LineTo(f64, f64),
    /// A cubic curve with control points (x1, y1) and (x2, y2) to (x, y).
    CubicTo(f64, f64, f64, f64, f64, f64),
    /// A quadratic curve with control point (x1, y1) to (x, y).
    QuadTo(f64, f64, f64, f64),
    /// Closes the sub-path.
    Close,
}

impl Path {
    /// An empty path in a `width` x `height` coordinate box.
    #[must_use]
    pub fn new(width: f64, height: f64) -> Path {
        Path {
            width,
            height,
            ops: Vec::new(),
        }
    }

    /// Starts a sub-path.
    #[must_use]
    pub fn move_to(mut self, x: f64, y: f64) -> Path {
        self.ops.push(PathOp::MoveTo(x, y));
        self
    }

    /// A straight line.
    #[must_use]
    pub fn line_to(mut self, x: f64, y: f64) -> Path {
        self.ops.push(PathOp::LineTo(x, y));
        self
    }

    /// A cubic curve.
    #[must_use]
    pub fn cubic_to(mut self, x1: f64, y1: f64, x2: f64, y2: f64, x: f64, y: f64) -> Path {
        self.ops.push(PathOp::CubicTo(x1, y1, x2, y2, x, y));
        self
    }

    /// A quadratic curve.
    #[must_use]
    pub fn quad_to(mut self, x1: f64, y1: f64, x: f64, y: f64) -> Path {
        self.ops.push(PathOp::QuadTo(x1, y1, x, y));
        self
    }

    /// Closes the sub-path.
    #[must_use]
    pub fn close(mut self) -> Path {
        self.ops.push(PathOp::Close);
        self
    }
}

/// A shadow cast outside the object.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shadow {
    /// Colour and opacity.
    pub color: Color,
    /// Blur radius.
    pub blur: Emu,
    /// How far the shadow is moved from the object.
    pub distance: Emu,
    /// Which way it is moved, in degrees clockwise from the right (90 = straight down).
    pub direction: f64,
}

impl Shadow {
    /// A shadow of `color`, blurred by `blur`, moved `distance` towards `direction` degrees.
    #[must_use]
    pub const fn new(color: Color, blur: Emu, distance: Emu, direction: f64) -> Shadow {
        Shadow {
            color,
            blur,
            distance,
            direction,
        }
    }
}

/// A mirror image below the object that fades out downwards.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Reflection {
    /// Opacity where the reflection meets the object, 0.0 to 1.0.
    pub opacity: f64,
    /// Where it has faded out, as a fraction of the object's height.
    pub reach: f64,
    /// Gap between the object and its reflection.
    pub distance: Emu,
}

impl Reflection {
    /// A reflection starting at `opacity` that fades out after `reach` of the height.
    #[must_use]
    pub const fn new(opacity: f64, reach: f64) -> Reflection {
        Reflection {
            opacity,
            reach,
            distance: Emu::ZERO,
        }
    }
}

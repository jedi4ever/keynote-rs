//! Drawn shapes: a path in slide coordinates with fill and stroke.

use crate::{Color, Fill, Frame};

/// One step of a path, in points on the slide.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PathOp {
    /// Start a new outline at (x, y).
    Move(f64, f64),
    /// A straight line to (x, y).
    Line(f64, f64),
    /// A cubic curve with control points (x1, y1), (x2, y2) to (x, y).
    Curve(f64, f64, f64, f64, f64, f64),
    /// Close the outline.
    Close,
}

/// An outline drawn along a path.
#[derive(Debug, Clone, PartialEq)]
pub struct Stroke {
    /// Line colour.
    pub color: Color,
    /// Line width in points.
    pub width: f64,
    /// Dash pattern in points (on, off, ...); empty for a solid line.
    pub dashes: Vec<f64>,
    /// Round line ends (and dots for dashes of length 0).
    pub round: bool,
}

/// A drawn shape (rectangle, line, arrow, free-form, ...). Its text, if any, is a separate
/// [`crate::TextBlock`] with the same frame.
#[derive(Debug, Clone, PartialEq)]
pub struct Shape {
    /// The shape's box on the slide.
    pub frame: Frame,
    /// The outline, already scaled, flipped and moved onto the slide.
    pub path: Vec<PathOp>,
    /// The paint inside the outline, when filled.
    pub fill: Option<Fill>,
    /// The line along the outline, when drawn.
    pub stroke: Option<Stroke>,
    /// Opacity from 0.0 to 1.0, when below 1.
    pub opacity: Option<f64>,
    /// Shadow, when shown.
    pub shadow: Option<crate::Shadow>,
    /// Kind of path as stored (e.g. `bezier`, `rectangle`), for diagnostics.
    pub kind: &'static str,
}

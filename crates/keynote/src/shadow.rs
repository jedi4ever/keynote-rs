//! Drop shadows of shapes and pictures.

use crate::Color;

/// A shadow cast by a shape or picture.
#[derive(Debug, Clone, PartialEq)]
pub struct Shadow {
    /// Colour, its alpha already multiplied by the shadow's opacity.
    pub color: Color,
    /// Offset to the right, in points.
    pub dx: f64,
    /// Offset downwards, in points.
    pub dy: f64,
    /// Blur radius in points.
    pub blur: f64,
    /// How the shadow is cast.
    pub kind: ShadowKind,
}

/// How a shadow is cast.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShadowKind {
    /// Offset copy of the outline (value 0).
    Drop,
    /// Flattened shadow on the floor under the object (1).
    Contact,
    /// Curved shadow under the bottom edge (2).
    Curved,
}

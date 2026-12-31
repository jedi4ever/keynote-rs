//! Object facts beside the paint: the reflection under a picture or shape, and what an
//! object says about itself (accessibility description, locking). ADR 0041.

/// A mirror image of the object below its bottom edge, fading out downwards.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Reflection {
    /// Opacity of the reflection where it touches the object, from 0.0 to 1.0.
    pub opacity: f64,
}

/// What an object says about itself, apart from how it is drawn.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ObjectInfo {
    /// The accessibility description (Keynote 6+ "Description" of a picture, movie or
    /// shape), read aloud by screen readers, when stored.
    pub description: Option<String>,
    /// Locked in Keynote (Arrange > Lock): it cannot be moved or edited there. It is drawn
    /// as usual.
    pub locked: bool,
}

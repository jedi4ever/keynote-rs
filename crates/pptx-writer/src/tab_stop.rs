//! Tab stops of a paragraph.

use crate::Emu;

/// A tab stop.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TabStop {
    /// Where it is, from the box's inner left edge.
    pub position: Emu,
    /// How text lines up at it.
    pub align: TabAlign,
}

impl TabStop {
    /// A stop at `position`.
    #[must_use]
    pub const fn new(position: Emu, align: TabAlign) -> TabStop {
        TabStop { position, align }
    }
}

/// How text lines up at a tab stop.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum TabAlign {
    /// Text starts at the stop.
    #[default]
    Left,
    /// Text is centred on it.
    Center,
    /// Text ends at it.
    Right,
    /// The decimal point sits at it.
    Decimal,
}

//! Text bodies: the box's layout and its paragraphs.

use crate::{Emu, Paragraph};

/// The text of a shape or table cell: paragraphs and how they sit in the box.
#[derive(Debug, Clone, PartialEq)]
pub struct TextBody {
    /// The paragraphs, in order.
    pub paragraphs: Vec<Paragraph>,
    /// Space between the box's edges and the text.
    pub insets: Insets,
    /// Lines wrap at the box's width (else they run on).
    pub wrap: bool,
    /// Where the text sits vertically.
    pub anchor: Anchor,
    /// Whether the box or the text adapts when the text does not fit.
    pub autofit: Autofit,
    /// Equal columns: how many, and the gap between two.
    pub columns: Option<(u32, Emu)>,
    /// With [`Autofit::Shrink`]: the fraction of their size the text is shown at until
    /// PowerPoint recomputes it (1 is full size; held to 0.01..=1).
    pub font_scale: f64,
}

impl Default for TextBody {
    fn default() -> TextBody {
        TextBody {
            paragraphs: Vec::new(),
            insets: Insets::default(),
            wrap: true,
            anchor: Anchor::Top,
            autofit: Autofit::None,
            columns: None,
            font_scale: 1.0,
        }
    }
}

impl TextBody {
    /// No paragraphs, PowerPoint's default insets, wrapping, anchored at the top.
    #[must_use]
    pub fn new() -> TextBody {
        TextBody::default()
    }

    /// Adds a paragraph.
    #[must_use]
    pub fn paragraph(mut self, paragraph: Paragraph) -> TextBody {
        self.paragraphs.push(paragraph);
        self
    }

    /// With these insets.
    #[must_use]
    pub fn insets(self, insets: Insets) -> TextBody {
        TextBody { insets, ..self }
    }

    /// Wrapping on or off.
    #[must_use]
    pub fn wrap(self, wrap: bool) -> TextBody {
        TextBody { wrap, ..self }
    }

    /// Anchored at the top, middle or bottom.
    #[must_use]
    pub fn anchor(self, anchor: Anchor) -> TextBody {
        TextBody { anchor, ..self }
    }

    /// What adapts when the text does not fit.
    #[must_use]
    pub fn autofit(self, autofit: Autofit) -> TextBody {
        TextBody { autofit, ..self }
    }

    /// Shown at this fraction of its size (with [`Autofit::Shrink`]).
    #[must_use]
    pub fn font_scale(self, font_scale: f64) -> TextBody {
        TextBody { font_scale, ..self }
    }

    /// `count` equal columns `gap` apart.
    #[must_use]
    pub fn columns(self, count: u32, gap: Emu) -> TextBody {
        TextBody {
            columns: Some((count, gap)),
            ..self
        }
    }
}

/// Space between a box's edges and its text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Insets {
    /// Left.
    pub left: Emu,
    /// Top.
    pub top: Emu,
    /// Right.
    pub right: Emu,
    /// Bottom.
    pub bottom: Emu,
}

impl Insets {
    /// No space.
    pub const ZERO: Insets = Insets {
        left: Emu::ZERO,
        top: Emu::ZERO,
        right: Emu::ZERO,
        bottom: Emu::ZERO,
    };

    /// Each side given.
    #[must_use]
    pub const fn new(left: Emu, top: Emu, right: Emu, bottom: Emu) -> Insets {
        Insets {
            left,
            top,
            right,
            bottom,
        }
    }
}

impl Default for Insets {
    /// PowerPoint's own: 0.1 inch left and right, 0.05 inch top and bottom.
    fn default() -> Insets {
        let side = Emu::new(91_440);
        let top = Emu::new(45_720);
        Insets {
            left: side,
            top,
            right: side,
            bottom: top,
        }
    }
}

/// Where text sits vertically in its box.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Anchor {
    /// At the top.
    #[default]
    Top,
    /// In the middle.
    Middle,
    /// At the bottom.
    Bottom,
}

/// What adapts when text does not fit its box.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Autofit {
    /// Nothing: text may overflow.
    #[default]
    None,
    /// The box grows or shrinks to the text (PowerPoint recomputes it when the text is
    /// edited; the stored size is what is shown until then).
    Shape,
    /// The text is made smaller to fit.
    Shrink,
}

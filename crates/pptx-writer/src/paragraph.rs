//! Paragraphs: alignment, spacing, indents, bullets, tab stops.

use crate::{Bullet, Emu, Run, TabStop};

/// A paragraph of runs.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Paragraph {
    /// The runs, in order.
    pub runs: Vec<Run>,
    /// Horizontal alignment.
    pub align: Align,
    /// List level, 0 to 8.
    pub level: u8,
    /// Where lines start, from the box's inner left edge.
    pub margin_left: Emu,
    /// Where the first line starts relative to `margin_left` (negative: a hanging indent,
    /// where the bullet sits).
    pub indent: Emu,
    /// Line spacing; `None` is single.
    pub line_spacing: Option<Spacing>,
    /// Space above the paragraph.
    pub space_before: Option<Spacing>,
    /// Space below the paragraph.
    pub space_after: Option<Spacing>,
    /// The bullet in front of the first line.
    pub bullet: Option<Bullet>,
    /// Tab stops, left to right.
    pub tabs: Vec<TabStop>,
    /// Runs right to left.
    pub right_to_left: bool,
    /// Size in points of the paragraph's end mark: the height of an empty paragraph.
    pub end_size: Option<f64>,
}

impl Paragraph {
    /// An empty, left-aligned paragraph.
    #[must_use]
    pub fn new() -> Paragraph {
        Paragraph::default()
    }

    /// Adds a run.
    #[must_use]
    pub fn run(mut self, run: Run) -> Paragraph {
        self.runs.push(run);
        self
    }

    /// With this alignment.
    #[must_use]
    pub fn align(self, align: Align) -> Paragraph {
        Paragraph { align, ..self }
    }

    /// At this list level (0 to 8).
    #[must_use]
    pub fn level(self, level: u8) -> Paragraph {
        Paragraph { level, ..self }
    }

    /// Lines start at `margin_left`; the first line `indent` further (negative: hanging).
    #[must_use]
    pub fn indents(self, margin_left: Emu, indent: Emu) -> Paragraph {
        Paragraph {
            margin_left,
            indent,
            ..self
        }
    }

    /// With this line spacing.
    #[must_use]
    pub fn line_spacing(self, spacing: Spacing) -> Paragraph {
        Paragraph {
            line_spacing: Some(spacing),
            ..self
        }
    }

    /// With space above.
    #[must_use]
    pub fn space_before(self, spacing: Spacing) -> Paragraph {
        Paragraph {
            space_before: Some(spacing),
            ..self
        }
    }

    /// With space below.
    #[must_use]
    pub fn space_after(self, spacing: Spacing) -> Paragraph {
        Paragraph {
            space_after: Some(spacing),
            ..self
        }
    }

    /// With a bullet.
    #[must_use]
    pub fn bullet(self, bullet: Bullet) -> Paragraph {
        Paragraph {
            bullet: Some(bullet),
            ..self
        }
    }

    /// Adds a tab stop.
    #[must_use]
    pub fn tab(mut self, stop: TabStop) -> Paragraph {
        self.tabs.push(stop);
        self
    }

    /// Right to left on or off.
    #[must_use]
    pub fn right_to_left(self, right_to_left: bool) -> Paragraph {
        Paragraph {
            right_to_left,
            ..self
        }
    }

    /// The end mark's size in points.
    #[must_use]
    pub fn end_size(self, points: f64) -> Paragraph {
        Paragraph {
            end_size: Some(points),
            ..self
        }
    }
}

/// Horizontal alignment.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Align {
    /// Left.
    #[default]
    Left,
    /// Centred.
    Center,
    /// Right.
    Right,
    /// Justified.
    Justify,
}

/// A line spacing or a space above or below.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Spacing {
    /// A multiple of the normal line height: 1.0 single, 2.0 double.
    Percent(f64),
    /// Exactly this many points.
    Points(f64),
}

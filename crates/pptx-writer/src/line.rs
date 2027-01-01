//! Outlines: width, colour, dashes, caps and end marks.

use crate::{Color, Emu};

/// An outline: width, colour, dash pattern, line caps and marks at the ends.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    /// Width.
    pub width: Emu,
    /// Colour.
    pub color: Color,
    /// Dash pattern.
    pub dash: Dash,
    /// How the ends of the line (and of each dash) look; `Round` also rounds corners.
    pub cap: LineCap,
    /// Mark at the start of an open path.
    pub head: Option<LineEnd>,
    /// Mark at the end of an open path.
    pub tail: Option<LineEnd>,
}

impl Line {
    /// A solid line.
    #[must_use]
    pub fn new(width: Emu, color: Color) -> Line {
        Line {
            width,
            color,
            dash: Dash::Solid,
            cap: LineCap::Flat,
            head: None,
            tail: None,
        }
    }

    /// With a dash pattern.
    #[must_use]
    pub fn dash(self, dash: Dash) -> Line {
        Line { dash, ..self }
    }

    /// With line caps.
    #[must_use]
    pub fn cap(self, cap: LineCap) -> Line {
        Line { cap, ..self }
    }

    /// With a mark at the start.
    #[must_use]
    pub fn head(self, end: LineEnd) -> Line {
        Line {
            head: Some(end),
            ..self
        }
    }

    /// With a mark at the end.
    #[must_use]
    pub fn tail(self, end: LineEnd) -> Line {
        Line {
            tail: Some(end),
            ..self
        }
    }
}

/// Dash patterns: DrawingML's presets, or a custom list.
#[derive(Debug, Clone, Default, PartialEq)]
pub enum Dash {
    /// No dashes.
    #[default]
    Solid,
    /// Dots.
    Dot,
    /// Dashes.
    Dash,
    /// Long dashes.
    LongDash,
    /// Dash, dot.
    DashDot,
    /// Long dash, dot.
    LongDashDot,
    /// Long dash, dot, dot.
    LongDashDotDot,
    /// Short dashes as wide as gaps, scaled with the line ("system" dash).
    SystemDash,
    /// Short dots, scaled with the line.
    SystemDot,
    /// Short dash, dot.
    SystemDashDot,
    /// Short dash, dot, dot.
    SystemDashDotDot,
    /// Pairs of (dash, gap) in multiples of the line width. PowerPoint draws these; some
    /// other programs draw them as solid lines.
    Custom(Vec<(f64, f64)>),
}

/// Line caps.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum LineCap {
    /// Ends cut off at the end point.
    #[default]
    Flat,
    /// Round ends (and round corners).
    Round,
    /// Square ends reaching half the width past the end point.
    Square,
}

/// A mark at the end of a line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LineEnd {
    /// Its shape.
    pub kind: LineEndKind,
    /// Its width, relative to the line.
    pub width: LineEndSize,
    /// Its length, relative to the line.
    pub length: LineEndSize,
}

impl LineEnd {
    /// A mark of medium width and length.
    #[must_use]
    pub const fn new(kind: LineEndKind) -> LineEnd {
        LineEnd {
            kind,
            width: LineEndSize::Medium,
            length: LineEndSize::Medium,
        }
    }
}

/// The shapes of line end marks DrawingML has.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineEndKind {
    /// A filled triangle.
    Triangle,
    /// A filled arrow head with a notch.
    Stealth,
    /// A filled diamond.
    Diamond,
    /// A filled circle.
    Oval,
    /// An open arrow head (two lines).
    Arrow,
}

/// Sizes of line end marks.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum LineEndSize {
    /// Small.
    Small,
    /// Medium.
    #[default]
    Medium,
    /// Large.
    Large,
}

//! Paragraph layout values beyond alignment and lists: tab stops and how line spacing is
//! measured (ADR 0039; facts in `docs/format/apxl.md` and `docs/format/keynote-iwa.md`,
//! "Paragraph layout").

/// How the text after a tab lines up at its stop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TabAlignment {
    /// The text starts at the stop.
    Left,
    /// The text is centred on the stop.
    Center,
    /// The text ends at the stop.
    Right,
    /// The decimal point sits at the stop.
    Decimal,
}

/// One tab stop of a paragraph.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TabStop {
    /// Where the stop is, in points from the text box's inner left edge.
    pub position: f64,
    /// How text lines up at it.
    pub alignment: TabAlignment,
}

/// How [`crate::Paragraph::line_spacing`] is measured (Keynote's Spacing menu).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LineSpacingMode {
    /// A multiple of the font's normal line height ("Lines").
    #[default]
    Relative,
    /// Lines at least this many points apart.
    AtLeast,
    /// Lines exactly this many points apart.
    Exactly,
    /// This many points between one line's bottom and the next one's top.
    Between,
}

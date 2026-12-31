//! One table cell: its value, span, style and the extras a spreadsheet cell can carry
//! (number format, control, formula).

use crate::{CellControl, CellFormat, CellValue};

/// One cell: its value and how many rows and columns it spans (1 for an unmerged cell).
/// For formula cells the value is the result the application stored.
#[derive(Debug, Clone, PartialEq)]
pub struct Cell {
    /// The value.
    pub value: CellValue,
    /// Rows spanned, at least 1.
    pub row_span: u32,
    /// Columns spanned, at least 1.
    pub column_span: u32,
    /// The cell's background (own style, else its area's, else banded rows), when known.
    pub fill: Option<crate::Fill>,
    /// Text properties of the cell's style (its area's, or its own), as far as read.
    pub text_style: crate::CharStyle,
    /// Paragraph alignment of the cell's style, when read.
    pub alignment: Option<crate::Alignment>,
    /// Rich text (several runs or paragraphs), in order; empty for a plain value. The
    /// value then holds the same text, plain.
    pub paragraphs: Vec<crate::Paragraph>,
    /// Vertical alignment of the cell's style, when read.
    pub vertical: Option<crate::VerticalAlign>,
    /// Space between the cell's edges and its text, in points (left, top, right, bottom).
    pub padding: Option<[f64; 4]>,
    /// How the value is shown (number, currency, date ... format), when stored.
    pub format: Option<CellFormat>,
    /// The control the cell shows (checkbox, star rating, slider ...), when stored.
    pub control: Option<CellControl>,
    /// The formula whose result `value` is, when the cell holds one.
    pub formula: Option<Formula>,
}

/// A formula cell's formula.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Formula {
    /// The formula as text, as Keynote 2-5 store it (e.g. `=SUM(A1:A3)`).
    Text(String),
    /// Keynote 6+ store a token tree, not text; it is not turned into text.
    Tokens,
}

impl Cell {
    /// An unmerged, unstyled cell holding `value`.
    #[must_use]
    pub fn new(value: CellValue) -> Self {
        Self::spanning(value, 1, 1)
    }

    /// An unstyled cell holding `value`, spanning `row_span` x `column_span` cells.
    #[must_use]
    pub fn spanning(value: CellValue, row_span: u32, column_span: u32) -> Self {
        Self {
            value,
            row_span,
            column_span,
            fill: None,
            text_style: crate::CharStyle::default(),
            alignment: None,
            paragraphs: Vec::new(),
            vertical: None,
            padding: None,
            format: None,
            control: None,
            formula: None,
        }
    }

    /// The value as Keynote shows it: formatted by [`Cell::format`] when there is one
    /// (a control's own drawing aside), else the plain value. Empty for empty, covered and
    /// unread cells.
    #[must_use]
    pub fn shown_text(&self) -> String {
        crate::cell_display::shown_text(&self.value, self.format.as_ref())
    }
}

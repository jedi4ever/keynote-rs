//! Styled text: paragraphs of runs with resolved character properties.

/// An RGB colour with alpha, each 0.0 to 1.0.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color {
    /// Red.
    pub red: f64,
    /// Green.
    pub green: f64,
    /// Blue.
    pub blue: f64,
    /// Opacity.
    pub alpha: f64,
}

/// Character properties of a run after style inheritance; `None` = not stored anywhere
/// in the chain (the application default applies).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CharStyle {
    /// PostScript font name, e.g. `Helvetica-Light`.
    pub font: Option<String>,
    /// Font size in points.
    pub size: Option<f64>,
    /// Bold.
    pub bold: Option<bool>,
    /// Italic.
    pub italic: Option<bool>,
    /// Text colour.
    pub color: Option<Color>,
}

/// Paragraph alignment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Alignment {
    /// Left.
    Left,
    /// Right.
    Right,
    /// Centred.
    Center,
    /// Justified.
    Justified,
    /// Follows the writing direction.
    Natural,
}

/// A stretch of text with one character style.
#[derive(Debug, Clone, PartialEq)]
pub struct Run {
    /// The text; a line break is U+2028, a tab `\t`.
    pub text: String,
    /// Its character properties.
    pub style: CharStyle,
    /// The hyperlink target, when the run is link text.
    pub link: Option<String>,
}

/// A styled paragraph.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Paragraph {
    /// Runs in order; adjacent runs differ in style.
    pub runs: Vec<Run>,
    /// Alignment, when stored.
    pub alignment: Option<Alignment>,
}

impl Paragraph {
    /// The paragraph's plain text.
    #[must_use]
    pub fn text(&self) -> String {
        self.runs.iter().map(|r| r.text.as_str()).collect()
    }

    /// Appends text, merging with the last run when style and link are the same.
    pub(crate) fn push(&mut self, text: &str, style: CharStyle, link: Option<&str>) {
        match self.runs.last_mut() {
            Some(last) if last.style == style && last.link.as_deref() == link => last.text.push_str(text),
            _ if text.is_empty() => {}
            _ => self.runs.push(Run {
                text: text.to_owned(),
                style,
                link: link.map(str::to_owned),
            }),
        }
    }
}

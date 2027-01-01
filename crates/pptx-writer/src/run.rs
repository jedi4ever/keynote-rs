//! Runs: stretches of text with one set of character properties.

use crate::Color;

/// A stretch of text with one set of character properties. A line break inside the
/// paragraph is `\n` or U+2028; a tab is `\t`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Run {
    /// The text.
    pub text: String,
    /// Font family name (e.g. `Helvetica Neue`); `None` is the theme's font.
    pub font: Option<String>,
    /// Size in points (1 to 4000).
    pub size: Option<f64>,
    /// Bold.
    pub bold: bool,
    /// Italic.
    pub italic: bool,
    /// Underline.
    pub underline: Underline,
    /// Strike-through.
    pub strike: Strike,
    /// Text colour; `None` is black.
    pub color: Option<Color>,
    /// Colour behind the letters.
    pub highlight: Option<Color>,
    /// Capitals.
    pub caps: Caps,
    /// Extra space between letters, in points (negative: tighter).
    pub letter_spacing: Option<f64>,
    /// Raised (positive) or lowered (negative) by this fraction of the size: 0.3 is a
    /// usual superscript, -0.25 a subscript.
    pub baseline: Option<f64>,
    /// Address the text links to.
    pub link: Option<String>,
    /// Language tag, e.g. `en-US` (the default).
    pub lang: Option<String>,
}

impl Run {
    /// Plain text in the default style.
    #[must_use]
    pub fn new(text: impl Into<String>) -> Run {
        Run {
            text: text.into(),
            ..Run::default()
        }
    }

    /// In this font family.
    #[must_use]
    pub fn font(self, font: impl Into<String>) -> Run {
        Run {
            font: Some(font.into()),
            ..self
        }
    }

    /// At this size in points.
    #[must_use]
    pub fn size(self, points: f64) -> Run {
        Run {
            size: Some(points),
            ..self
        }
    }

    /// Bold on or off.
    #[must_use]
    pub fn bold(self, bold: bool) -> Run {
        Run { bold, ..self }
    }

    /// Italic on or off.
    #[must_use]
    pub fn italic(self, italic: bool) -> Run {
        Run { italic, ..self }
    }

    /// With an underline.
    #[must_use]
    pub fn underline(self, underline: Underline) -> Run {
        Run { underline, ..self }
    }

    /// Struck through.
    #[must_use]
    pub fn strike(self, strike: Strike) -> Run {
        Run { strike, ..self }
    }

    /// In this colour.
    #[must_use]
    pub fn color(self, color: Color) -> Run {
        Run {
            color: Some(color),
            ..self
        }
    }

    /// Highlighted in this colour.
    #[must_use]
    pub fn highlight(self, color: Color) -> Run {
        Run {
            highlight: Some(color),
            ..self
        }
    }

    /// In capitals.
    #[must_use]
    pub fn caps(self, caps: Caps) -> Run {
        Run { caps, ..self }
    }

    /// With extra letter spacing in points.
    #[must_use]
    pub fn letter_spacing(self, points: f64) -> Run {
        Run {
            letter_spacing: Some(points),
            ..self
        }
    }

    /// Raised or lowered by a fraction of the size.
    #[must_use]
    pub fn baseline(self, fraction: f64) -> Run {
        Run {
            baseline: Some(fraction),
            ..self
        }
    }

    /// Linking to an address.
    #[must_use]
    pub fn link(self, url: impl Into<String>) -> Run {
        Run {
            link: Some(url.into()),
            ..self
        }
    }

    /// In this language.
    #[must_use]
    pub fn lang(self, tag: impl Into<String>) -> Run {
        Run {
            lang: Some(tag.into()),
            ..self
        }
    }
}

/// Underlines.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Underline {
    /// None.
    #[default]
    None,
    /// One line.
    Single,
    /// Two lines.
    Double,
}

/// Strike-through lines.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Strike {
    /// None.
    #[default]
    None,
    /// One line.
    Single,
    /// Two lines.
    Double,
}

/// Capitals.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Caps {
    /// As typed.
    #[default]
    None,
    /// All capitals.
    All,
    /// Small capitals.
    Small,
}

//! Bullets in front of list paragraphs.

use crate::Color;

/// A bullet character with its own font, colour and size.
#[derive(Debug, Clone, PartialEq)]
pub struct Bullet {
    /// The character (or short text) shown.
    pub character: String,
    /// Its font, when not the text's.
    pub font: Option<String>,
    /// Its colour, when not the text's.
    pub color: Option<Color>,
    /// Its size relative to the text (1.0 = same size), from 0.25 to 4.0.
    pub size: Option<f64>,
}

impl Bullet {
    /// A bullet showing `character` in the text's font, colour and size.
    #[must_use]
    pub fn char(character: impl Into<String>) -> Bullet {
        Bullet {
            character: character.into(),
            font: None,
            color: None,
            size: None,
        }
    }

    /// In this font.
    #[must_use]
    pub fn font(self, font: impl Into<String>) -> Bullet {
        Bullet {
            font: Some(font.into()),
            ..self
        }
    }

    /// In this colour.
    #[must_use]
    pub fn color(self, color: Color) -> Bullet {
        Bullet {
            color: Some(color),
            ..self
        }
    }

    /// At this size relative to the text.
    #[must_use]
    pub fn size(self, relative: f64) -> Bullet {
        Bullet {
            size: Some(relative),
            ..self
        }
    }
}

//! Pictures, and movies or sounds shown by a poster picture.

use crate::{Geometry, Image, Line, MediaFile, Reflection, Shadow, Transform};

/// A picture on a slide.
#[derive(Debug, Clone, PartialEq)]
pub struct Picture {
    /// Where the visible part sits.
    pub transform: Transform,
    /// The picture.
    pub image: Image,
    /// Fractions of the picture cut away: left, top, right, bottom.
    pub crop: [f64; 4],
    /// Opacity, 0.0 to 1.0.
    pub opacity: f64,
    /// The outline of the part that shows (a mask); the whole box by default.
    pub geometry: Geometry,
    /// A line around it.
    pub line: Option<Line>,
    /// Shadow.
    pub shadow: Option<Shadow>,
    /// Reflection.
    pub reflection: Option<Reflection>,
    /// Alternative text for screen readers.
    pub description: Option<String>,
}

impl Picture {
    /// `image` stretched over the box.
    #[must_use]
    pub fn new(transform: Transform, image: Image) -> Picture {
        Picture {
            transform,
            image,
            crop: [0.0; 4],
            opacity: 1.0,
            geometry: Geometry::Rect,
            line: None,
            shadow: None,
            reflection: None,
            description: None,
        }
    }

    /// Only part of the picture shows: fractions cut from each side.
    #[must_use]
    pub fn crop(self, left: f64, top: f64, right: f64, bottom: f64) -> Picture {
        Picture {
            crop: [left, top, right, bottom],
            ..self
        }
    }

    /// See-through.
    #[must_use]
    pub fn opacity(self, opacity: f64) -> Picture {
        Picture { opacity, ..self }
    }

    /// Only the inside of this outline shows.
    #[must_use]
    pub fn geometry(self, geometry: Geometry) -> Picture {
        Picture { geometry, ..self }
    }

    /// With a line around it.
    #[must_use]
    pub fn line(self, line: Line) -> Picture {
        Picture {
            line: Some(line),
            ..self
        }
    }

    /// With a shadow.
    #[must_use]
    pub fn shadow(self, shadow: Shadow) -> Picture {
        Picture {
            shadow: Some(shadow),
            ..self
        }
    }

    /// With a reflection.
    #[must_use]
    pub fn reflection(self, reflection: Reflection) -> Picture {
        Picture {
            reflection: Some(reflection),
            ..self
        }
    }

    /// With alternative text.
    #[must_use]
    pub fn description(self, text: impl Into<String>) -> Picture {
        Picture {
            description: Some(text.into()),
            ..self
        }
    }
}

/// A movie or sound, shown by its poster picture until it plays.
#[derive(Debug, Clone, PartialEq)]
pub struct Movie {
    /// Where it sits.
    pub transform: Transform,
    /// The movie or sound file.
    pub media: MediaFile,
    /// The picture shown before it plays.
    pub poster: Image,
    /// Alternative text for screen readers.
    pub description: Option<String>,
}

impl Movie {
    /// `media` at `transform`, showing `poster`.
    #[must_use]
    pub fn new(transform: Transform, media: MediaFile, poster: Image) -> Movie {
        Movie {
            transform,
            media,
            poster,
            description: None,
        }
    }

    /// With alternative text.
    #[must_use]
    pub fn description(self, text: impl Into<String>) -> Movie {
        Movie {
            description: Some(text.into()),
            ..self
        }
    }
}

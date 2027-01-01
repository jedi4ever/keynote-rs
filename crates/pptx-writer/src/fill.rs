//! How areas are painted.

use crate::{Color, GradientStop, Image};

/// The paint inside a shape, a table cell or a slide's background.
#[derive(Debug, Clone, Default, PartialEq)]
pub enum Fill {
    /// Not painted.
    #[default]
    None,
    /// One colour.
    Solid(Color),
    /// A straight gradient.
    Linear {
        /// Stops from start to end.
        stops: Vec<GradientStop>,
        /// Direction in degrees clockwise: 0 runs left to right, 90 top to bottom.
        angle: f64,
    },
    /// A gradient from the centre outwards.
    Radial {
        /// Stops from the centre to the edge.
        stops: Vec<GradientStop>,
    },
    /// A picture.
    Picture(PictureFill),
}

impl Fill {
    /// One colour.
    #[must_use]
    pub fn solid(color: Color) -> Fill {
        Fill::Solid(color)
    }

    /// A straight gradient at `angle` degrees clockwise (0 = left to right).
    #[must_use]
    pub fn linear(stops: Vec<GradientStop>, angle: f64) -> Fill {
        Fill::Linear { stops, angle }
    }

    /// A gradient from the centre outwards.
    #[must_use]
    pub fn radial(stops: Vec<GradientStop>) -> Fill {
        Fill::Radial { stops }
    }

    /// A picture stretched over the area.
    #[must_use]
    pub fn picture(image: Image) -> Fill {
        Fill::Picture(PictureFill::new(image))
    }
}

/// A picture as paint: stretched over the area (optionally inside insets, to fit it) or
/// repeated as tiles, with part of it cut away and made see-through if asked.
#[derive(Debug, Clone, PartialEq)]
pub struct PictureFill {
    /// The picture.
    pub image: Image,
    /// Fractions of the picture cut away: left, top, right, bottom.
    pub crop: [f64; 4],
    /// Fractions of the area left free around the stretched picture: left, top, right,
    /// bottom (negative values let it overhang, which crops it to the area).
    pub inset: [f64; 4],
    /// Repeat the picture at this scale of its own size instead of stretching it.
    pub tile: Option<f64>,
    /// Opacity, 0.0 to 1.0.
    pub opacity: f64,
}

impl PictureFill {
    /// The picture stretched over the whole area.
    #[must_use]
    pub fn new(image: Image) -> PictureFill {
        PictureFill {
            image,
            crop: [0.0; 4],
            inset: [0.0; 4],
            tile: None,
            opacity: 1.0,
        }
    }

    /// Cuts fractions of the picture away before it is placed.
    #[must_use]
    pub fn crop(self, left: f64, top: f64, right: f64, bottom: f64) -> PictureFill {
        PictureFill {
            crop: [left, top, right, bottom],
            ..self
        }
    }

    /// Leaves fractions of the area free around the picture.
    #[must_use]
    pub fn inset(self, left: f64, top: f64, right: f64, bottom: f64) -> PictureFill {
        PictureFill {
            inset: [left, top, right, bottom],
            ..self
        }
    }

    /// Repeats the picture at `scale` times its own size.
    #[must_use]
    pub fn tiled(self, scale: f64) -> PictureFill {
        PictureFill {
            tile: Some(scale),
            ..self
        }
    }

    /// Makes the picture see-through.
    #[must_use]
    pub fn opacity(self, opacity: f64) -> PictureFill {
        PictureFill { opacity, ..self }
    }
}

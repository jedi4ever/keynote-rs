//! How an area is painted: slide backgrounds now, shape fills later.

use crate::{Color, Size};

/// Linear or radial.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GradientKind {
    /// Along a line at `angle`.
    Linear,
    /// From the centre outwards.
    Radial,
}

/// A paint.
#[derive(Debug, Clone, PartialEq)]
pub enum Fill {
    /// One colour.
    Color(Color),
    /// A gradient: stops as (position 0.0 to 1.0, colour), angle in radians
    /// (counter-clockwise from the x axis, as stored).
    Gradient {
        /// Linear or radial.
        kind: GradientKind,
        /// Colour stops in order.
        stops: Vec<(f64, Color)>,
        /// Direction of a linear gradient.
        angle: f64,
    },
    /// A picture: `entry` is the package entry; `tile` repeats it at `size`, otherwise it
    /// is scaled to the area.
    Image {
        /// The picture's package entry, when stored.
        entry: Option<String>,
        /// Repeat the picture.
        tile: bool,
        /// How the picture is scaled to the area.
        scale: PictureScale,
        /// Tile size in points, when stored.
        size: Option<Size>,
        /// The application theme picture this fill names when `entry` is `None` (Keynote 6+:
        /// such pictures ship with Keynote and are not in the file).
        asset: Option<String>,
        /// A colour laid over the stored picture at its alpha (Keynote 6+).
        tint: Option<Color>,
    },
}

impl Fill {
    /// This fill with every colour replaced by `paint(colour)`; a picture is left as it is.
    #[must_use]
    pub fn recoloured(self, paint: &dyn Fn(Color) -> Color) -> Self {
        match self {
            Self::Color(colour) => Self::Color(paint(colour)),
            Self::Gradient { kind, stops, angle } => Self::Gradient {
                kind,
                stops: stops
                    .into_iter()
                    .map(|(at, colour)| (at, paint(colour)))
                    .collect(),
                angle,
            },
            picture @ Self::Image { .. } => picture,
        }
    }
}

/// How a picture fill is scaled (Keynote 6+ picture fill field 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PictureScale {
    /// Original size, centred (value 0).
    Original,
    /// Stretched to the area (1).
    Stretch,
    /// Repeated (2).
    Tile,
    /// Covers the area, cropped (3).
    #[default]
    Fill,
    /// Fits inside the area (4).
    Fit,
}

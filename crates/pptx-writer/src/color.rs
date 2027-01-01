//! Colours and gradient stops.

/// An sRGB colour with an opacity from 0.0 (invisible) to 1.0.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color {
    /// Red.
    pub red: u8,
    /// Green.
    pub green: u8,
    /// Blue.
    pub blue: u8,
    /// Opacity, 0.0 to 1.0.
    pub alpha: f64,
}

impl Color {
    /// An opaque colour.
    #[must_use]
    pub const fn rgb(red: u8, green: u8, blue: u8) -> Color {
        Color {
            red,
            green,
            blue,
            alpha: 1.0,
        }
    }

    /// The same colour with opacity `alpha` (0.0 to 1.0).
    #[must_use]
    pub fn with_alpha(self, alpha: f64) -> Color {
        Color { alpha, ..self }
    }

    /// `RRGGBB` in capitals.
    pub(crate) fn hex(self) -> String {
        format!("{:02X}{:02X}{:02X}", self.red, self.green, self.blue)
    }
}

/// One stop of a gradient: a colour at a position from 0.0 (start) to 1.0 (end).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GradientStop {
    /// Where the stop sits, 0.0 to 1.0.
    pub position: f64,
    /// Its colour.
    pub color: Color,
}

impl GradientStop {
    /// A stop of `color` at `position` (0.0 to 1.0).
    #[must_use]
    pub const fn new(position: f64, color: Color) -> GradientStop {
        GradientStop { position, color }
    }
}

//! Display P3 to sRGB: both use the sRGB transfer curve and the D65 white point, so the
//! conversion is linearise, one 3x3 matrix, encode. Out-of-gamut results are clipped.
//! The model keeps P3 colours as stored (ADR 0035); this is the view for sRGB-only outputs.

use crate::{Color, ColorSpace};

const P3_TO_SRGB: [[f64; 3]; 3] = [
    [1.224_940_1, -0.224_940_4, 0.0],
    [-0.042_056_9, 1.042_057_1, 0.0],
    [-0.019_637_6, -0.078_636_1, 1.098_273_5],
];

fn linear(c: f64) -> f64 {
    if c <= 0.040_45 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn encoded(c: f64) -> f64 {
    let c = c.clamp(0.0, 1.0);
    if c <= 0.003_130_8 {
        12.92 * c
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

/// Display P3 channels (0.0 to 1.0) as sRGB channels.
fn p3_to_srgb(rgb: [f64; 3]) -> [f64; 3] {
    let l = rgb.map(linear);
    P3_TO_SRGB.map(|row| encoded(row[0] * l[0] + row[1] * l[1] + row[2] * l[2]))
}

impl Color {
    /// An sRGB colour.
    #[must_use]
    pub const fn new(red: f64, green: f64, blue: f64, alpha: f64) -> Self {
        Self {
            red,
            green,
            blue,
            alpha,
            space: ColorSpace::Srgb,
        }
    }

    /// This colour in sRGB: unchanged when it is sRGB, else converted and clipped to the
    /// sRGB gamut.
    #[must_use]
    pub fn to_srgb(&self) -> Self {
        match self.space {
            ColorSpace::Srgb => *self,
            ColorSpace::DisplayP3 => {
                let [red, green, blue] = p3_to_srgb([self.red, self.green, self.blue]);
                Self::new(red, green, blue, self.alpha)
            }
        }
    }
}

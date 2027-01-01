//! Lengths, positions and turns.

/// EMU per point (1/72 inch).
pub(crate) const PER_POINT: f64 = 12_700.0;
/// The largest coordinate DrawingML allows (`ST_Coordinate`).
pub(crate) const MAX_COORDINATE: i64 = 27_273_042_316_900;

/// A length in English Metric Units, the unit of DrawingML: 914,400 per inch, 12,700 per
/// point, 9,525 per pixel at 96 dpi.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Emu(i64);

impl Emu {
    /// Zero.
    pub const ZERO: Emu = Emu(0);

    /// A length of `emu` units.
    #[must_use]
    pub const fn new(emu: i64) -> Emu {
        Emu(emu)
    }

    /// A length in points. Not-a-number is 0; lengths beyond what DrawingML can store are
    /// held at its limit.
    #[must_use]
    pub fn from_points(points: f64) -> Emu {
        Emu(round(points * PER_POINT))
    }

    /// A length in pixels at 96 per inch.
    #[must_use]
    pub fn from_pixels(pixels: f64) -> Emu {
        Emu(round(pixels * 9_525.0))
    }

    /// A length in inches.
    #[must_use]
    pub fn from_inches(inches: f64) -> Emu {
        Emu(round(inches * 914_400.0))
    }

    /// The number of units.
    #[must_use]
    pub const fn get(self) -> i64 {
        self.0
    }

    /// The length in points.
    #[must_use]
    #[allow(clippy::cast_precision_loss)] // lengths stay far below 2^52
    pub fn to_points(self) -> f64 {
        self.0 as f64 / PER_POINT
    }
}

impl std::ops::Add for Emu {
    type Output = Emu;
    fn add(self, other: Emu) -> Emu {
        Emu(self.0.saturating_add(other.0))
    }
}

impl std::iter::Sum for Emu {
    fn sum<I: Iterator<Item = Emu>>(iter: I) -> Emu {
        iter.fold(Emu::ZERO, |a, b| a + b)
    }
}

impl std::fmt::Display for Emu {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// `v` rounded to a whole number inside DrawingML's coordinate range; not-a-number is 0.
#[must_use]
#[allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)] // clamped first
pub(crate) fn round(v: f64) -> i64 {
    if v.is_nan() {
        return 0;
    }
    let limit = MAX_COORDINATE as f64;
    v.clamp(-limit, limit).round() as i64
}

/// Where an object sits on the slide: its unturned box and how it is turned and mirrored.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Transform {
    /// Left edge.
    pub x: Emu,
    /// Top edge.
    pub y: Emu,
    /// Width.
    pub width: Emu,
    /// Height.
    pub height: Emu,
    /// Turn about the box's centre, in degrees clockwise.
    pub rotation: f64,
    /// Mirrored left to right.
    pub flip_horizontal: bool,
    /// Mirrored top to bottom.
    pub flip_vertical: bool,
}

impl Transform {
    /// An unturned box.
    #[must_use]
    pub fn new(x: Emu, y: Emu, width: Emu, height: Emu) -> Transform {
        Transform {
            x,
            y,
            width,
            height,
            ..Transform::default()
        }
    }

    /// The same box turned `degrees` clockwise about its centre.
    #[must_use]
    pub fn rotated(self, degrees: f64) -> Transform {
        Transform {
            rotation: degrees,
            ..self
        }
    }

    /// The same box mirrored.
    #[must_use]
    pub fn flipped(self, horizontal: bool, vertical: bool) -> Transform {
        Transform {
            flip_horizontal: horizontal,
            flip_vertical: vertical,
            ..self
        }
    }
}

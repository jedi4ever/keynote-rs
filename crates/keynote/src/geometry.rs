//! Sizes and frames in points (1/72 inch), origin at the slide's top left, y downwards.

/// A width and height in points.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Size {
    /// Width in points.
    pub width: f64,
    /// Height in points.
    pub height: f64,
}

/// The unrotated bounding box of an object on the slide, in points.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    /// Left edge.
    pub x: f64,
    /// Top edge.
    pub y: f64,
    /// Width.
    pub width: f64,
    /// Height.
    pub height: f64,
}

impl Size {
    /// A size from two finite, non-negative numbers.
    pub(crate) fn checked(width: f64, height: f64) -> Option<Self> {
        let ok = |v: f64| v.is_finite() && v >= 0.0;
        (ok(width) && ok(height)).then_some(Self { width, height })
    }

    /// Parses `"800 600"` (Keynote 1 attributes).
    pub(crate) fn parse_pair(text: &str) -> Option<Self> {
        let (width, height) = parse_pair(text)?;
        Self::checked(width, height)
    }
}

impl Frame {
    /// A frame from a finite position and a valid size.
    pub(crate) fn checked(x: f64, y: f64, size: Size) -> Option<Self> {
        (x.is_finite() && y.is_finite()).then_some(Self {
            x,
            y,
            width: size.width,
            height: size.height,
        })
    }
}

/// Two numbers separated by whitespace.
pub(crate) fn parse_pair(text: &str) -> Option<(f64, f64)> {
    let mut parts = text.split_whitespace().map(str::parse::<f64>);
    let pair = (parts.next()?.ok()?, parts.next()?.ok()?);
    parts.next().is_none().then_some(pair)
}

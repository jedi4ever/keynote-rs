//! Units and colours: Keynote's points and colours as the writer's EMU and sRGB.

use pptx_writer::{Color, Emu, Transform};

/// Points (1 Keynote slide unit) as EMU: a 1024-point-wide slide is 1024 points wide in
/// PowerPoint too, so font sizes keep their proportion to the slide.
pub(crate) fn emu(points: f64) -> Emu {
    Emu::from_points(points)
}

/// A frame as an unturned transform.
pub(crate) fn transform(f: &keynote::Frame) -> Transform {
    Transform::new(emu(f.x), emu(f.y), emu(f.width.max(0.0)), emu(f.height.max(0.0)))
}

/// The visible part of a picture or movie, flipped and turned as stored (Keynote turns
/// counter-clockwise, DrawingML clockwise; the flip comes before the turn in both).
pub(crate) fn media_transform(m: &keynote::Media, visible: &keynote::Frame) -> Transform {
    let turn = m.visible_turn() % 360.0;
    transform(visible)
        .rotated(if turn == 0.0 { 0.0 } else { -turn })
        .flipped(m.flip.0, m.flip.1)
}

/// A Keynote colour (Display P3 converted) as 8-bit sRGB with its opacity.
pub(crate) fn color(c: &keynote::Color) -> Color {
    let c = c.to_srgb();
    Color::rgb(byte(c.red), byte(c.green), byte(c.blue)).with_alpha(if c.alpha.is_finite() {
        c.alpha.clamp(0.0, 1.0)
    } else {
        1.0
    })
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // clamped to 0..=255 first
fn byte(channel: f64) -> u8 {
    if channel.is_nan() {
        return 0;
    }
    (channel.clamp(0.0, 1.0) * 255.0).round() as u8
}

/// The opacity factor of a Keynote object (`None` is opaque).
pub(crate) fn opacity(value: Option<f64>) -> f64 {
    value.filter(|v| v.is_finite()).map_or(1.0, |v| v.clamp(0.0, 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours_become_bytes_and_display_p3_is_converted() {
        let red = keynote::Color {
            red: 1.0,
            green: 0.0,
            blue: 0.0,
            alpha: 0.5,
            space: keynote::ColorSpace::Srgb,
        };
        let c = color(&red);
        assert_eq!((c.red, c.green, c.blue), (255, 0, 0));
        assert!((c.alpha - 0.5).abs() < 1e-9);
        let p3 = keynote::Color {
            space: keynote::ColorSpace::DisplayP3,
            alpha: 1.0,
            ..red
        };
        let wide = color(&p3);
        assert_eq!(wide.red, 255, "P3 red is beyond sRGB: clamped");
        assert!(wide.green == 0 && wide.blue == 0);
        assert_eq!(emu(1.5).get(), 19_050);
    }
}

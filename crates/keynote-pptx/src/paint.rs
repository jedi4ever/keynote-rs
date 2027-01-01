//! Paints: fills (colour, gradients, pictures in Keynote's five scalings) and strokes.

use pptx_writer::{Color, Dash, Fill, GradientStop, Line, LineCap, PictureFill};

use crate::context::Context;
use crate::units::{color, emu};
use crate::Loss;

/// The grey the HTML renderer paints where a picture is not in the file.
const GREY: Color = Color::rgb(0xA8, 0xA8, 0xA8);

/// Picture pixels per point when PowerPoint sizes a tile: it takes a picture without a
/// stored resolution as 96 per inch, Keynote shows one pixel per point.
const TILE_SCALE: f64 = 96.0 / 72.0;

/// A fill for an area `width` x `height` points large (picture scaling needs the size).
pub(crate) fn fill(f: &keynote::Fill, width: f64, height: f64, cx: &mut Context) -> Fill {
    match f {
        keynote::Fill::Color(c) => Fill::solid(color(c)),
        keynote::Fill::Gradient { kind, stops, angle } => {
            let stops = stops
                .iter()
                .map(|(at, c)| GradientStop::new(*at, color(c)))
                .collect();
            match kind {
                // Keynote turns counter-clockwise from the x axis, DrawingML clockwise.
                keynote::GradientKind::Linear => Fill::linear(stops, -angle.to_degrees()),
                keynote::GradientKind::Radial => Fill::radial(stops),
            }
        }
        keynote::Fill::Image {
            entry: Some(entry),
            scale,
            size,
            ..
        } => match cx.image(entry) {
            Some(image) => Fill::Picture(scaled(PictureFill::new(image), *scale, *size, width, height)),
            None => Fill::solid(GREY),
        },
        keynote::Fill::Image { entry: None, .. } => {
            cx.left_out.add(Loss::ThemePicture, 1);
            Fill::solid(GREY)
        }
    }
}

/// Keynote's scaling as crop (picture larger than the area) or inset (smaller) fractions.
fn scaled(
    fill: PictureFill,
    scale: keynote::PictureScale,
    stored: Option<keynote::Size>,
    width: f64,
    height: f64,
) -> PictureFill {
    use keynote::PictureScale as S;
    let natural = stored
        .map(|s| (s.width, s.height))
        .or_else(|| fill.image.pixel_size().map(|(w, h)| (f64::from(w), f64::from(h))))
        .filter(|(w, h)| *w > 0.0 && *h > 0.0 && width > 0.0 && height > 0.0);
    let Some((nw, nh)) = natural else { return fill };
    let factor = match scale {
        S::Stretch => return fill,
        S::Tile => return fill.tiled(TILE_SCALE),
        S::Original => 1.0,
        S::Fill => (width / nw).max(height / nh),
        S::Fit => (width / nw).min(height / nh),
    };
    let (shown_w, shown_h) = (nw * factor, nh * factor);
    // Per axis: a picture wider than the area loses equal parts left and right; a narrower
    // one leaves equal space.
    let cut = |shown: f64, area: f64| {
        if shown > area {
            ((shown - area) / 2.0 / shown, 0.0)
        } else {
            (0.0, (area - shown) / 2.0 / area)
        }
    };
    let ((crop_x, inset_x), (crop_y, inset_y)) = (cut(shown_w, width), cut(shown_h, height));
    fill.crop(crop_x, crop_y, crop_x, crop_y)
        .inset(inset_x, inset_y, inset_x, inset_y)
}

/// A stroke as a line. Keynote's dash pattern becomes the nearest preset dash: ONLYOFFICE
/// draws custom dashes solid (PowerPoint reads both), so presets keep dashes visible there.
pub(crate) fn line(s: &keynote::Stroke) -> Line {
    let width = s.width.max(0.0);
    let dash = match s.dashes.first() {
        None => Dash::Solid,
        Some(on) => {
            let w = width.max(0.1);
            if *on <= 1.5 * w {
                Dash::SystemDot
            } else if *on <= 3.5 * w {
                Dash::SystemDash
            } else if *on <= 6.0 * w {
                Dash::Dash
            } else {
                Dash::LongDash
            }
        }
    };
    let cap = if s.round { LineCap::Round } else { LineCap::Flat };
    Line::new(emu(width), color(&s.color)).dash(dash).cap(cap)
}

#[cfg(test)]
#[path = "paint_tests.rs"]
mod tests;

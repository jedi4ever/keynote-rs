use std::fmt::Write;

use keynote::{Color, Fill, GradientKind};

use crate::escape::escape;

pub(crate) fn rgba(c: &Color) -> String {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let byte = |v: f64| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!(
        "rgba({},{},{},{})",
        byte(c.red),
        byte(c.green),
        byte(c.blue),
        c.alpha.clamp(0.0, 1.0)
    )
}

/// CSS `background` declarations for a fill. Keynote's gradient angle is counter-clockwise
/// from the x axis; CSS's is clockwise from "to top".
pub(crate) fn fill_css(fill: &Fill, url: &dyn Fn(&str) -> String) -> String {
    match fill {
        Fill::Color(c) => format!("background:{};", rgba(c)),
        Fill::Gradient { kind, stops, angle } => {
            let mut list = String::new();
            for (position, color) in stops {
                let _ = write!(list, ",{} {:.1}%", rgba(color), position * 100.0);
            }
            match kind {
                GradientKind::Linear => format!(
                    "background:linear-gradient({:.1}deg{list});",
                    90.0 - angle.to_degrees()
                ),
                GradientKind::Radial => format!("background:radial-gradient(circle{list});"),
            }
        }
        // Keynote shows tiles at the picture's own pixel size over black (the stored tile
        // size is half that in the one sample, dir 9 `slide-bg.key`), and a picture whose
        // data is not in the file (a theme asset) as libetonyek's grey.
        Fill::Image {
            entry: Some(entry),
            tile,
            ..
        } => {
            let src = escape(&url(entry));
            if *tile {
                format!("background:#000 url('{src}') repeat;")
            } else {
                format!("background:#000 url('{src}') center/cover no-repeat;")
            }
        }
        Fill::Image { entry: None, .. } => "background:#a8a8a8;".to_owned(),
    }
}

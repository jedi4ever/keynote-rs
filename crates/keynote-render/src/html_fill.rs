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
        Fill::Image {
            entry: Some(entry),
            tile,
            size,
        } => {
            let src = escape(&url(entry));
            match (tile, size) {
                (true, Some(s)) => format!(
                    "background:url('{src}') repeat;background-size:{}px {}px;",
                    s.width, s.height
                ),
                (true, None) => format!("background:url('{src}') repeat;"),
                _ => format!("background:url('{src}') center/cover no-repeat;"),
            }
        }
        Fill::Image { entry: None, .. } => String::new(),
    }
}

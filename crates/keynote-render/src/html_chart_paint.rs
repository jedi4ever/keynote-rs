//! SVG paint for chart fills: colours inline, gradients and tiled pictures as `<defs>`
//! entries whose ids are derived from their content (equal ids mean equal definitions).

use std::collections::hash_map::DefaultHasher;
use std::fmt::Write;
use std::hash::{Hash, Hasher};

use keynote::{Fill, GradientKind, Stroke};

use crate::escape::escape;
use crate::html_fill::rgba;

fn id(seed: &str) -> String {
    let mut hasher = DefaultHasher::new();
    seed.hash(&mut hasher);
    format!("kn-chart-{:016x}", hasher.finish())
}

/// The `fill` attribute value for `fill` (`none` without one); definitions go to `defs`.
pub(crate) fn paint(fill: Option<&Fill>, defs: &mut String, url: &dyn Fn(&str) -> String) -> String {
    match fill {
        None => "none".to_owned(),
        Some(Fill::Color(c)) => rgba(c),
        Some(Fill::Gradient { kind, stops, angle }) => {
            let mut body = String::new();
            for (offset, color) in stops {
                let _ = write!(body, "<stop offset=\"{offset}\" stop-color=\"{}\"/>", rgba(color));
            }
            let (dx, dy) = (angle.cos() / 2.0, -angle.sin() / 2.0);
            let element = match kind {
                GradientKind::Linear => format!(
                    "linearGradient x1=\"{:.3}\" y1=\"{:.3}\" x2=\"{:.3}\" y2=\"{:.3}\"",
                    0.5 - dx,
                    0.5 - dy,
                    0.5 + dx,
                    0.5 + dy
                ),
                GradientKind::Radial => "radialGradient".to_owned(),
            };
            let name = element.split(' ').next().unwrap_or_default().to_owned();
            let id = id(&format!("{element}{body}"));
            let _ = write!(defs, "<{element} id=\"{id}\">{body}</{name}>");
            format!("url(#{id})")
        }
        Some(Fill::Image {
            entry: Some(entry),
            size,
            ..
        }) => {
            let (w, h) = size.map_or((100.0, 100.0), |s| (s.width.max(1.0), s.height.max(1.0)));
            let href = escape(&url(entry));
            let id = id(&format!("{href}{w}x{h}"));
            let _ = write!(
                defs,
                "<pattern id=\"{id}\" patternUnits=\"userSpaceOnUse\" width=\"{w}\" height=\"{h}\">\
<image href=\"{href}\" width=\"{w}\" height=\"{h}\" preserveAspectRatio=\"none\"/></pattern>"
            );
            format!("url(#{id})")
        }
        Some(Fill::Image { entry: None, .. }) => "#a8a8a8".to_owned(),
    }
}

/// `stroke` attributes for a line (`stroke="none"` without one).
pub(crate) fn stroke_attributes(stroke: Option<&Stroke>) -> String {
    stroke.map_or_else(
        || " stroke=\"none\"".to_owned(),
        |s| format!(" stroke=\"{}\" stroke-width=\"{}\"", rgba(&s.color), s.width),
    )
}

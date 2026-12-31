//! Shading of 3D chart faces (ADR 0033): a fixed light, solid colours shaded directly,
//! other paints veiled in black or white.

use std::fmt::Write;

use keynote::{Color, Fill};

use crate::chart_3d::P3;
use crate::chart_svg::Svg;

/// Where the light comes from: above, front and a little left (inferred from Keynote's
/// pictures: tops lightest, fronts at the material colour, right-hand sides darkest).
const LIGHT: P3 = [-0.3, 0.75, -0.6];

/// Brightness of a face with outward `normal`: 0.7 facing away from the light, up to 1.2.
pub(crate) fn light(normal: P3) -> f64 {
    let length = LIGHT.iter().map(|v| v * v).sum::<f64>().sqrt();
    let dot = normal.iter().zip(LIGHT).map(|(n, l)| n * l).sum::<f64>() / length;
    0.7 + 0.5 * dot.max(0.0)
}

/// `color` at `brightness` (below 1 darker, above 1 mixed towards white).
pub(crate) fn shaded(color: Color, brightness: f64) -> Color {
    let channel = |c: f64| {
        if brightness <= 1.0 {
            c * brightness
        } else {
            c + (1.0 - c) * (brightness - 1.0) * 2.0
        }
    };
    Color {
        red: channel(color.red),
        green: channel(color.green),
        blue: channel(color.blue),
        alpha: color.alpha,
        space: color.space,
    }
}

/// A filled polygon through `points` in `paint` at `brightness`: solid colours are shaded
/// directly, other paints get a black or white veil.
pub(crate) fn polygon(svg: &mut Svg<'_>, points: &[P3], paint: Option<&Fill>, brightness: f64) {
    let mut list = String::new();
    for p in points {
        let _ = write!(
            list,
            "{}{:.2},{:.2}",
            if list.is_empty() { "" } else { " " },
            p[0],
            p[1]
        );
    }
    if let Some(Fill::Color(color)) = paint {
        let fill = crate::css_color::svg(&shaded(*color, brightness));
        let _ = write!(svg.body, "<polygon points=\"{list}\" fill=\"{fill}\"/>");
        return;
    }
    let fill = svg.paint(paint);
    let _ = write!(svg.body, "<polygon points=\"{list}\" fill=\"{fill}\"/>");
    let (veil, opacity) = if brightness < 1.0 {
        ("#000", 1.0 - brightness)
    } else {
        ("#fff", (brightness - 1.0) * 2.0)
    };
    if opacity > 0.01 {
        let _ = write!(
            svg.body,
            "<polygon points=\"{list}\" fill=\"{veil}\" fill-opacity=\"{opacity:.2}\"/>"
        );
    }
}

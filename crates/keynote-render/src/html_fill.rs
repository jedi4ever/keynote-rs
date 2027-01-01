use std::fmt::Write;

use keynote::{Fill, GradientKind, PictureScale};

use crate::escape::escape;

use crate::css_color::declarations;

/// CSS `background` declarations for a fill. Keynote's gradient angle is counter-clockwise
/// from the x axis; CSS's is clockwise from "to top".
pub(crate) fn fill_css(fill: &Fill, url: &dyn Fn(&str) -> String) -> String {
    match fill {
        Fill::Color(c) => declarations("background", &[c], &|paint| paint(c)),
        Fill::Gradient { kind, stops, angle } => {
            let colors: Vec<_> = stops.iter().map(|(_, c)| c).collect();
            let gradient = |paint: &dyn Fn(&keynote::Color) -> String| {
                let mut list = String::new();
                for (position, color) in stops {
                    let _ = write!(list, ",{} {:.1}%", paint(color), position * 100.0);
                }
                match kind {
                    GradientKind::Linear => {
                        format!("linear-gradient({:.1}deg{list})", 90.0 - angle.to_degrees())
                    }
                    GradientKind::Radial => format!("radial-gradient(circle{list})"),
                }
            };
            declarations("background", &colors, &gradient)
        }
        // Keynote shows tiles at the picture's own pixel size over black (the stored tile
        // size is half that in the one sample, dir 9 `slide-bg.key`), and a picture whose
        // data is not in the file (a theme asset) as libetonyek's grey.
        Fill::Image {
            entry: Some(entry),
            scale,
            size,
            tint,
            ..
        } => {
            let src = escape(&url(entry));
            // A tint is a layer of its colour over the picture.
            let over = tint.as_ref().map_or_else(String::new, |t| {
                let c = crate::css_color::rgba(t);
                format!("linear-gradient({c},{c}),")
            });
            let fit = match (scale, size) {
                (PictureScale::Tile, _) => return format!("background:{over}#000 url('{src}') repeat;"),
                (PictureScale::Original, Some(s)) => format!("center/{}px {}px", s.width, s.height),
                (PictureScale::Original, None) => "center".to_owned(),
                (PictureScale::Stretch, _) => "center/100% 100%".to_owned(),
                (PictureScale::Fit, _) => "center/contain".to_owned(),
                (PictureScale::Fill, _) => "center/cover".to_owned(),
            };
            format!("background:{over}url('{src}') {fit} no-repeat;")
        }
        // A picture of the application's theme is not in the file: grey, and its name kept
        // in a custom property so tools can tell which picture is missing.
        Fill::Image {
            entry: None, asset, ..
        } => {
            let name: String = asset
                .iter()
                .flat_map(|a| a.chars())
                .filter(|c| c.is_ascii_alphanumeric() || "/_-. ".contains(*c))
                .collect();
            if name.is_empty() {
                "background:#a8a8a8;".to_owned()
            } else {
                format!("background:#a8a8a8;--theme-asset:'{name}';")
            }
        }
    }
}

//! A text shape stored with height 0 grows with its text: Keynote paints its fill and
//! border around the text, however tall the text sets (downloaded decks: a title band
//! across the top of the slide whose shape is 1926 x 0 shows as a band as tall as its
//! title in Keynote's thumbnail). Such a shape is drawn as the background of its text box
//! instead of as a flat outline of no height.

use std::fmt::Write as _;

use keynote::{Layer, Shape, TextBlock};

/// The paint (`background`, `outline`) for the text box drawn next, when shape `i` grows
/// with that text: it has no height, a fill or a stroke, and the next layer is a text box
/// with the same left edge, top and width (the same drawable, read as shape then text).
pub(crate) fn grown_paint(
    shapes: &[Shape],
    i: usize,
    next: Option<&Layer>,
    text: &[TextBlock],
    url: &dyn Fn(&str) -> String,
) -> Option<String> {
    let shape = shapes.get(i)?;
    let Some(&Layer::Text(j)) = next else { return None };
    let frame = text.get(j)?.frame?;
    let s = shape.frame;
    let same = |a: f64, b: f64| (a - b).abs() < 0.01;
    // Its height, its width or both are the text's own.
    let grows = s.height == 0.0 || s.width == 0.0;
    if !grows || !same(s.x, frame.x) || !same(s.y, frame.y) || !same(s.width, frame.width) {
        return None;
    }
    if shape.fill.is_none() && shape.stroke.is_none() {
        return None;
    }
    let mut css = shape
        .fill
        .as_ref()
        .map(|f| crate::html_fill::fill_css(f, url))
        .unwrap_or_default();
    if let Some(stroke) = &shape.stroke {
        let style = if stroke.dashes.is_empty() {
            "solid"
        } else {
            "dashed"
        };
        // Centred on the box's edge, as a shape's line is centred on its outline.
        let _ = write!(
            css,
            "outline:{:.2}px {style} {};outline-offset:-{:.2}px;",
            stroke.width,
            crate::css_color::exact(&stroke.color),
            stroke.width / 2.0
        );
    }
    // The shape's own opacity is not applied (CSS cannot fade the paint without the text).
    Some(css)
}

/// A text box's CSS (`class`: `box`, `box middle`, `box bottom`) with the grown shape's
/// paint: the box loses its zero height and grows with the text, so the paint covers it;
/// it grows down from its top, around it (middle) or up to it (bottom), as text sits in a
/// box of size 0 x 0.
pub(crate) fn with_paint(css: &str, class: &str, paint: &str) -> String {
    let css = css.replacen("height:0px;", "", 1);
    let shift = if class.contains(" middle") {
        "translateY(-50%)"
    } else if class.contains(" bottom") {
        "translateY(-100%)"
    } else {
        return format!("{css}{paint}");
    };
    if css.contains("transform:") {
        format!(
            "{}{paint}",
            css.replacen("transform:", &format!("transform:{shift} "), 1)
        )
    } else {
        format!("{css}{paint}transform:{shift};")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use keynote::{Color, Fill, Frame};

    fn frame(height: f64) -> Frame {
        Frame {
            x: -3.0,
            y: -1.5,
            width: 1926.0,
            height,
        }
    }

    fn band(height: f64) -> Shape {
        let blue = Color {
            red: 0.1,
            green: 0.5,
            blue: 0.9,
            alpha: 1.0,
            space: keynote::ColorSpace::Srgb,
        };
        Shape {
            frame: frame(height),
            path: Vec::new(),
            fill: Some(Fill::Color(blue)),
            stroke: None,
            opacity: None,
            shadow: None,
            reflection: None,
            info: keynote::ObjectInfo::default(),
            kind: "rectangle",
        }
    }

    fn title() -> TextBlock {
        TextBlock {
            frame: Some(frame(0.0)),
            ..TextBlock::default()
        }
    }

    #[test]
    fn a_filled_shape_of_height_0_paints_the_text_box_after_it() {
        let url = |s: &str| s.to_owned();
        let next = Some(&Layer::Text(0));
        let paint = grown_paint(&[band(0.0)], 0, next, &[title()], &url).unwrap();
        assert!(paint.starts_with("background:rgba("), "{paint}");
        let css = with_paint("left:-3px;top:-1.5px;width:1926px;height:0px;", "box", &paint);
        assert!(!css.contains("height:"), "{css}");
        assert!(!css.contains("transform"), "a top-aligned box grows down: {css}");
    }

    /// Keynote places a grown box by its vertical alignment around the stored top, as it
    /// places text in a 0 x 0 box (downloaded decks: two middle-aligned filled boxes of
    /// different heights sit centred on their stored points in Keynote's thumbnail).
    #[test]
    fn a_grown_box_sits_around_its_point_by_vertical_alignment() {
        let css = "left:0px;top:500px;width:900px;height:0px;";
        let middle = with_paint(css, "box middle", "background:red;");
        assert!(
            middle.ends_with("background:red;transform:translateY(-50%);"),
            "{middle}"
        );
        let bottom = with_paint(css, "box bottom", "");
        assert!(bottom.ends_with("transform:translateY(-100%);"), "{bottom}");
        let turned = with_paint("top:5px;height:0px;transform:rotate(-9.00deg);", "box middle", "");
        assert_eq!(turned, "top:5px;transform:translateY(-50%) rotate(-9.00deg);");
    }

    /// A box as wide as its text (width 0) is painted around its text too (downloaded
    /// decks: red labels behind three lines of a closing slide, a black band behind a
    /// turned caption).
    #[test]
    fn a_filled_shape_of_width_0_paints_the_text_box_after_it() {
        let url = |s: &str| s.to_owned();
        let spot = Frame {
            width: 0.0,
            ..frame(0.0)
        };
        let shape = Shape {
            frame: spot,
            ..band(0.0)
        };
        let text = [TextBlock {
            frame: Some(spot),
            ..TextBlock::default()
        }];
        let paint = grown_paint(&[shape], 0, Some(&Layer::Text(0)), &text, &url).unwrap();
        let css = with_paint(
            "left:-3px;top:-1.5px;height:0px;max-width:var(--sw);",
            "box auto",
            &paint,
        );
        assert!(
            css.contains("background:rgba(") && !css.contains("height:0px"),
            "{css}"
        );
    }

    #[test]
    fn shapes_with_a_height_or_without_text_after_them_stay_shapes() {
        let url = |s: &str| s.to_owned();
        let text = [title()];
        assert!(grown_paint(&[band(40.0)], 0, Some(&Layer::Text(0)), &text, &url).is_none());
        assert!(grown_paint(&[band(0.0)], 0, Some(&Layer::Shape(0)), &text, &url).is_none());
        assert!(grown_paint(&[band(0.0)], 0, None, &text, &url).is_none());
        let bare = Shape {
            fill: None,
            ..band(0.0)
        };
        assert!(grown_paint(&[bare], 0, Some(&Layer::Text(0)), &text, &url).is_none());
    }
}

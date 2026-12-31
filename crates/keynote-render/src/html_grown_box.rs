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
    let grows = s.height == 0.0 && s.width > 0.0;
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

/// A text box's CSS with the grown shape's paint: the box loses its zero height and grows
/// with the text, so the paint covers it.
pub(crate) fn with_paint(css: &str, paint: &str) -> String {
    format!("{}{paint}", css.replacen("height:0px;", "", 1))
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
        let css = with_paint("left:-3px;top:-1.5px;width:1926px;height:0px;", &paint);
        assert!(!css.contains("height:"), "{css}");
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

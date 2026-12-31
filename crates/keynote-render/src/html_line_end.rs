//! Line end marks (arrow heads, dots, ...) as SVG paths drawn with the line's colour.

use std::fmt::Write as _;

use keynote::{PathOp, Shape};

/// The line end marks of `shape`, already placed on the slide.
pub(crate) fn marks(shape: &Shape) -> Vec<(Vec<PathOp>, bool)> {
    shape.line_end_marks()
}

/// SVG `<path>` elements for `marks`, relative to `(ox, oy)`: filled marks are filled with the
/// line colour, open ones are drawn with the line.
pub(crate) fn marks_svg(shape: &Shape, marks: &[(Vec<PathOp>, bool)], ox: f64, oy: f64) -> String {
    let Some(stroke) = &shape.stroke else {
        return String::new();
    };
    let color = crate::css_color::svg(&stroke.color);
    let mut out = String::new();
    for (path, filled) in marks {
        let d = crate::html_shape::svg_path(path, ox, oy);
        if *filled {
            let _ = write!(out, "<path d=\"{d}\" fill=\"{color}\"/>");
        } else {
            let _ = write!(
                out,
                "<path d=\"{d}\" fill=\"none\" stroke=\"{color}\" stroke-width=\"{:.2}\"/>",
                stroke.width
            );
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use keynote::{Color, Frame, LineEnd, PathOp, Shape, Stroke};

    #[test]
    fn a_line_with_an_end_arrow_draws_a_filled_head_at_its_end() {
        let arrow = LineEnd {
            path: vec![
                PathOp::Move(0.0, 0.0),
                PathOp::Line(3.0, 6.0),
                PathOp::Line(6.0, 0.0),
                PathOp::Close,
            ],
            end_point: (3.0, 0.0),
            filled: true,
            name: None,
        };
        let shape = Shape {
            frame: Frame {
                x: 0.0,
                y: 0.0,
                width: 100.0,
                height: 0.0,
            },
            path: vec![PathOp::Move(0.0, 10.0), PathOp::Line(100.0, 10.0)],
            fill: None,
            stroke: Some(Stroke {
                color: Color {
                    red: 1.0,
                    green: 0.0,
                    blue: 0.0,
                    alpha: 1.0,
                    ..Color::default()
                },
                width: 2.0,
                dashes: Vec::new(),
                round: false,
                start: None,
                end: Some(arrow),
            }),
            opacity: None,
            shadow: None,
            reflection: None,
            info: keynote::ObjectInfo::default(),
            kind: "bezier",
        };
        let mut html = String::new();
        crate::html_shape::shape_html(&shape, &|s| s.to_owned(), &mut html);
        // The head's tip lies on the line's end (100, 10), drawn in a canvas starting at -pad.
        let paths = html.matches("<path").count();
        assert_eq!(paths, 2, "{html}");
        assert!(html.contains("fill=\"rgba(255,0,0,1)\"/>"), "{html}");
    }
}

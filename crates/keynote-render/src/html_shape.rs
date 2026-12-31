//! Shapes as HTML: the fill is a box clipped to the path (so colour, gradient and picture
//! fills reuse the background CSS), the border an SVG path on top.

use std::fmt::Write as _;

use keynote::{PathOp, Shape};

use crate::html_fill::fill_css;

/// Slack around the frame for the SVG canvas (borders, rotated corners).
const PAD: f64 = 4.0;

/// The path as SVG `d`, relative to `(ox, oy)`.
pub(crate) fn svg_path(path: &[PathOp], ox: f64, oy: f64) -> String {
    let mut svg = String::new();
    for op in path {
        let _ = match *op {
            PathOp::Move(px, py) => write!(svg, "M{:.2} {:.2}", px - ox, py - oy),
            PathOp::Line(px, py) => write!(svg, "L{:.2} {:.2}", px - ox, py - oy),
            PathOp::Curve(ax, ay, bx, by, px, py) => write!(
                svg,
                "C{:.2} {:.2} {:.2} {:.2} {:.2} {:.2}",
                ax - ox,
                ay - oy,
                bx - ox,
                by - oy,
                px - ox,
                py - oy
            ),
            PathOp::Close => write!(svg, "Z"),
        };
    }
    svg
}

/// Left, top, right, bottom of every point of the path (control points included).
fn extent(path: &[PathOp]) -> Option<(f64, f64, f64, f64)> {
    let mut points = Vec::new();
    for op in path {
        match *op {
            PathOp::Move(px, py) | PathOp::Line(px, py) => points.push((px, py)),
            PathOp::Curve(ax, ay, bx, by, px, py) => points.extend([(ax, ay), (bx, by), (px, py)]),
            PathOp::Close => {}
        }
    }
    let fold = |f: fn(f64, f64) -> f64, start: f64, pick: fn(&(f64, f64)) -> f64| {
        points.iter().map(pick).fold(start, f)
    };
    let left = fold(f64::min, f64::MAX, |p| p.0);
    let top = fold(f64::min, f64::MAX, |p| p.1);
    let right = fold(f64::max, f64::MIN, |p| p.0);
    let bottom = fold(f64::max, f64::MIN, |p| p.1);
    (left <= right).then_some((left, top, right, bottom))
}

pub(crate) fn shape_html(shape: &Shape, url: &dyn Fn(&str) -> String, out: &mut String) {
    if shape.fill.is_none() && shape.stroke.is_none() {
        return;
    }
    let marks = crate::html_line_end::marks(shape);
    let all: Vec<PathOp> = marks.iter().flat_map(|(m, _)| m.iter().copied()).collect();
    let Some((left, top, right, bottom)) = extent(&[shape.path.as_slice(), &all].concat()) else {
        return;
    };
    let pad = PAD + shape.stroke.as_ref().map_or(0.0, |s| s.width);
    let (width, height) = (right - left + 2.0 * pad, bottom - top + 2.0 * pad);
    let (left, top) = (left - pad, top - pad);
    let path = svg_path(&shape.path, left, top);
    let opacity = shape
        .opacity
        .map(|o| format!("opacity:{o:.3};"))
        .unwrap_or_default();
    crate::html_shadow::contact_html(&shape.frame, shape.shadow.as_ref(), out);
    let shadow = crate::html_shadow::shadow_css(shape.shadow.as_ref());
    let shadow = shadow.trim_start_matches(';');
    // The canvas reaches `gap` below the frame: the mirror line is the frame's bottom edge.
    let gap = top + height - (shape.frame.y + shape.frame.height);
    let reflection =
        crate::html_reflection::reflection_css(shape.reflection.as_ref(), gap, height, shape.frame.height);
    let label = shape
        .info
        .description
        .as_deref()
        .map(|d| format!(" role=\"img\" aria-label=\"{}\"", crate::escape::escape(d)))
        .unwrap_or_default();
    let _ = write!(
        out,
        "<div class=\"shape\"{label} style=\"left:{left:.2}px;top:{top:.2}px;width:{width:.2}px;height:{height:.2}px;{opacity}{shadow}{reflection}\">"
    );
    if let Some(fill) = &shape.fill {
        let _ = write!(
            out,
            "<div class=\"shape-fill\" style=\"{}clip-path:path('{path}')\"></div>",
            fill_css(fill, url)
        );
    }
    if let Some(stroke) = &shape.stroke {
        let dashes = if stroke.dashes.is_empty() {
            String::new()
        } else {
            let list: Vec<String> = stroke.dashes.iter().map(|v| format!("{v:.2}")).collect();
            format!(" stroke-dasharray=\"{}\"", list.join(" "))
        };
        // A dash of (nearly) no length is a dot: Keynote draws it round.
        let dotted = stroke.dashes.iter().step_by(2).any(|d| *d < 0.5);
        let cap = if stroke.round || dotted {
            " stroke-linecap=\"round\""
        } else {
            ""
        };
        let dashes = format!("{dashes}{cap}");
        let _ = write!(
            out,
            "<svg width=\"{width:.2}\" height=\"{height:.2}\"><path d=\"{path}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{:.2}\"{dashes}/>{}</svg>",
            crate::css_color::svg(&stroke.color),
            stroke.width,
            crate::html_line_end::marks_svg(shape, &marks, left, top)
        );
    }
    out.push_str("</div>");
}

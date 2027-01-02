//! Keynote 1 drawn objects (facts: `docs/format/apxl1.md`): `shape` (`path` in its own
//! units, placed by `transformation="a b c d tx ty"`), `line` (`tail` to `head`), `image`
//! (`image-data`, `natural-size` under the transformation) and `textbox` (`size`,
//! `transformation`, `content`). Styles come from the object, then its prototypes.

use crate::apxl1_slide::Keynote1;
use crate::apxl_geometry::attribute_frame;
use crate::geometry::parse_pair;
use crate::xml_tree::Element;
use crate::{Frame, Media, MediaKind, PathOp, Shape, Size, TextBlock};

/// An affine `a b c d tx ty`: x' = a x + c y + tx, y' = b x + d y + ty; identity when absent.
fn transformation(element: &Element) -> Option<[f64; 6]> {
    let Some(text) = element.attribute("transformation") else {
        return Some([1.0, 0.0, 0.0, 1.0, 0.0, 0.0]);
    };
    let parts: Vec<f64> = text
        .split_whitespace()
        .map(str::parse)
        .collect::<Result<_, _>>()
        .ok()?;
    let values: [f64; 6] = parts.try_into().ok()?;
    values.iter().all(|v| v.is_finite()).then_some(values)
}

fn place(path: &[PathOp], m: [f64; 6]) -> Vec<PathOp> {
    let at = |px: f64, py: f64| (m[0] * px + m[2] * py + m[4], m[1] * px + m[3] * py + m[5]);
    path.iter()
        .map(|op| match *op {
            PathOp::Move(px, py) => {
                let (px, py) = at(px, py);
                PathOp::Move(px, py)
            }
            PathOp::Line(px, py) => {
                let (px, py) = at(px, py);
                PathOp::Line(px, py)
            }
            PathOp::Curve(ax, ay, bx, by, px, py) => {
                let ((ax, ay), (bx, by), (px, py)) = (at(ax, ay), at(bx, by), at(px, py));
                PathOp::Curve(ax, ay, bx, by, px, py)
            }
            PathOp::Close => PathOp::Close,
        })
        .collect()
}

fn painted<'a>(
    k1: &Keynote1<'a, '_>,
    element: &'a Element,
    path: Vec<PathOp>,
    kind: &'static str,
) -> Option<Shape> {
    let (x, y, width, height) = crate::iwa_shape_bounds::bounds(&path)?;
    let frame = Frame::checked(x, y, Size::checked(width, height)?)?;
    let chain = k1.chain(element);
    let fill = if kind == "line" { None } else { chain.fill() };
    let stroke = chain.stroke();
    if fill.is_none() && stroke.is_none() {
        return None;
    }
    Some(Shape {
        frame,
        path,
        fill,
        stroke,
        opacity: chain.opacity(),
        shadow: chain.shadow(),
        reflection: None,
        info: locked_info(element),
        kind,
    })
}

/// Keynote 1 `locked="true"` (e.g. the full-slide picture of the `Photo` masters).
fn locked_info(element: &Element) -> crate::ObjectInfo {
    crate::ObjectInfo {
        locked: element.attribute("locked") == Some("true"),
        ..crate::ObjectInfo::default()
    }
}

/// A `shape`: its `path` (SVG-like `M L C Z`) placed on the slide.
pub(crate) fn shape<'a>(k1: &Keynote1<'a, '_>, element: &'a Element) -> Option<Shape> {
    let path = crate::apxl_shape::parse_path(element.attribute("path")?);
    let placed = place(&path, transformation(element)?);
    painted(k1, element, placed, "path")
}

/// A `line` from `tail` to `head`.
pub(crate) fn line<'a>(k1: &Keynote1<'a, '_>, element: &'a Element) -> Option<Shape> {
    let (tx, ty) = parse_pair(element.attribute("tail")?)?;
    let (hx, hy) = parse_pair(element.attribute("head")?)?;
    painted(
        k1,
        element,
        vec![PathOp::Move(tx, ty), PathOp::Line(hx, hy)],
        "line",
    )
}

/// An `image`: framed when its transformation only scales and moves it.
pub(crate) fn image<'a>(k1: &Keynote1<'a, '_>, element: &'a Element) -> Media {
    let natural = element.attribute("natural-size").and_then(Size::parse_pair);
    let frame = natural
        .zip(transformation(element))
        .and_then(|(size, [a, b, c, d, tx, ty])| {
            let upright = b.abs() < 1e-9 && c.abs() < 1e-9 && a > 0.0 && d > 0.0;
            upright
                .then(|| Frame::checked(tx, ty, Size::checked(a * size.width, d * size.height)?))
                .flatten()
        });
    let chain = k1.chain(element);
    Media {
        kind: MediaKind::Image,
        frame,
        entry: element.attribute("image-data").map(str::to_owned),
        poster: None,
        crop: None,
        playback: None,
        opacity: chain.opacity(),
        shadow: chain.shadow(),
        cutout: None,
        source: None,
        reflection: None,
        info: locked_info(element),
        flip: (false, false),
        rotation: 0.0,
        baseline: None,
        mask_turn: 0.0,
    }
}

/// A `textbox`: its `content`, styled by the prototype text box's `content`.
pub(crate) fn text_box<'a>(k1: &Keynote1<'a, '_>, element: &'a Element) -> TextBlock {
    let chain = k1.chain(element);
    let fallbacks: Vec<&Element> = chain.0[1..].iter().filter_map(|p| p.child("content")).collect();
    let Some(content) = element.child("content") else {
        return TextBlock::default();
    };
    let mut block = crate::apxl1_text::content_block(content, &fallbacks).at(attribute_frame(element));
    block.opacity = chain.opacity();
    block
}

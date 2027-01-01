//! Placement (`a:xfrm`) and outlines (`a:prstGeom`, `a:custGeom`).

use std::fmt::Write as _;

use crate::units::MAX_COORDINATE;
use crate::write::xml::{angle, emu, whole};
use crate::{Geometry, Path, PathOp, Transform};

/// The transform element `tag` (`a:xfrm` in shapes, `p:xfrm` in graphic frames).
pub(crate) fn xfrm(tag: &str, t: &Transform) -> String {
    let mut attrs = String::new();
    let turn = angle(t.rotation);
    if turn != 0 {
        let _ = write!(attrs, " rot=\"{turn}\"");
    }
    if t.flip_horizontal {
        attrs += " flipH=\"1\"";
    }
    if t.flip_vertical {
        attrs += " flipV=\"1\"";
    }
    let (lo, hi) = (-MAX_COORDINATE, MAX_COORDINATE);
    format!(
        "<{tag}{attrs}><a:off x=\"{}\" y=\"{}\"/><a:ext cx=\"{}\" cy=\"{}\"/></{tag}>",
        emu(t.x, lo, hi),
        emu(t.y, lo, hi),
        emu(t.width, 0, hi),
        emu(t.height, 0, hi)
    )
}

/// The outline element for `geometry`.
pub(crate) fn geometry(geometry: &Geometry) -> String {
    match geometry {
        Geometry::Rect => "<a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom>".to_owned(),
        Geometry::Ellipse => "<a:prstGeom prst=\"ellipse\"><a:avLst/></a:prstGeom>".to_owned(),
        Geometry::Path(path) => custom(path),
    }
}

/// Path coordinates are whole numbers: the path's box is scaled up to at least 100,000
/// units a side so curves keep their shape.
fn custom(path: &Path) -> String {
    let finite = |v: f64| if v.is_finite() && v > 0.0 { v } else { 1.0 };
    let (width, height) = (finite(path.width), finite(path.height));
    let scale = (100_000.0 / width.max(height)).max(1.0);
    let hi = MAX_COORDINATE;
    let unit = |v: f64| whole(v * scale, -hi, hi);
    let pt = |x: f64, y: f64| format!("<a:pt x=\"{}\" y=\"{}\"/>", unit(x), unit(y));
    let mut out = format!(
        "<a:custGeom><a:avLst/><a:gdLst/><a:ahLst/><a:cxnLst/><a:rect l=\"l\" t=\"t\" r=\"r\" b=\"b\"/>\
         <a:pathLst><a:path w=\"{}\" h=\"{}\">",
        whole(width * scale, 1, hi),
        whole(height * scale, 1, hi)
    );
    // A path must start with a move; steps before the first one start at the origin.
    let mut started = false;
    for op in &path.ops {
        if !started && !matches!(op, PathOp::MoveTo(..)) {
            let _ = write!(out, "<a:moveTo>{}</a:moveTo>", pt(0.0, 0.0));
        }
        started = true;
        let step = match *op {
            PathOp::MoveTo(x, y) => format!("<a:moveTo>{}</a:moveTo>", pt(x, y)),
            PathOp::LineTo(x, y) => format!("<a:lnTo>{}</a:lnTo>", pt(x, y)),
            PathOp::CubicTo(ax, ay, bx, by, x, y) => {
                format!(
                    "<a:cubicBezTo>{}{}{}</a:cubicBezTo>",
                    pt(ax, ay),
                    pt(bx, by),
                    pt(x, y)
                )
            }
            PathOp::QuadTo(ax, ay, x, y) => format!("<a:quadBezTo>{}{}</a:quadBezTo>", pt(ax, ay), pt(x, y)),
            PathOp::Close => "<a:close/>".to_owned(),
        };
        out.push_str(&step);
    }
    out + "</a:path></a:pathLst></a:custGeom>"
}

/// `p:cNvPr`: id, name and alternative text; `inner` goes inside (a movie's click action).
pub(crate) fn non_visual(id: u32, name: &str, description: Option<&str>, inner: &str) -> String {
    let name = crate::write::xml::esc(name);
    let descr = description
        .map(|d| format!(" descr=\"{}\"", crate::write::xml::esc(d)))
        .unwrap_or_default();
    if inner.is_empty() {
        format!("<p:cNvPr id=\"{id}\" name=\"{name}\"{descr}/>")
    } else {
        format!("<p:cNvPr id=\"{id}\" name=\"{name}\"{descr}>{inner}</p:cNvPr>")
    }
}

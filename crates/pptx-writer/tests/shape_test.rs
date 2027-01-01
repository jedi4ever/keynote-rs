//! Shapes from paths: bezier curves, several sub-paths, fills (solid, gradient, picture),
//! strokes with preset dashes and line ends, shadows, reflections and opacity.
mod support;

use pptx_writer::{
    Color, Dash, Fill, Geometry, Line, LineCap, LineEnd, LineEndKind, Path, Presentation, Reflection, Shadow,
    Shape, Slide, Transform,
};
use support::{pt, Element, Package};

fn frame() -> Transform {
    Transform::new(pt(200.0), pt(200.0), pt(600.0), pt(600.0))
}

fn written(shape: Shape) -> (Package, Element) {
    let mut deck = Presentation::new(pt(1920.0), pt(1080.0));
    let mut slide = Slide::new();
    slide.push(shape);
    deck.push(slide);
    let pkg = Package::read(&deck.to_bytes().unwrap());
    let sp = pkg.slide(1).find("p:sp").clone();
    (pkg, sp)
}

fn heart() -> Path {
    Path::new(600.0, 600.0)
        .move_to(300.0, 150.0)
        .cubic_to(300.0, 0.0, 0.0, 0.0, 0.0, 225.0)
        .cubic_to(0.0, 400.0, 300.0, 500.0, 300.0, 600.0)
        .line_to(600.0, 225.0)
        .quad_to(600.0, 0.0, 300.0, 150.0)
        .close()
}

#[test]
fn a_path_keeps_its_curves_in_order_scaled_to_whole_units() {
    let (_, sp) = written(Shape::new(frame(), Geometry::Path(heart())));
    let xfrm = sp.find("a:xfrm");
    assert_eq!(
        (xfrm.find("a:off").int("x"), xfrm.find("a:ext").int("cx")),
        (200 * 12_700, 600 * 12_700)
    );
    let path = sp.find("a:custGeom").find("a:path");
    assert_eq!(
        path.child_names(),
        [
            "a:moveTo",
            "a:cubicBezTo",
            "a:cubicBezTo",
            "a:lnTo",
            "a:quadBezTo",
            "a:close"
        ]
    );
    let (w, h) = (path.int("w"), path.int("h"));
    assert!(
        w >= 100_000 && w == h,
        "box scaled up so curves keep their shape: {w} x {h}"
    );
    let curve: Vec<(i64, i64)> = path.all("a:cubicBezTo")[0]
        .all("a:pt")
        .iter()
        .map(|p| (p.int("x"), p.int("y")))
        .collect();
    assert_eq!(curve, [(w / 2, 0), (0, 0), (0, w * 3 / 8)]);
}

#[test]
fn sub_paths_stay_in_one_path_so_a_reversed_one_is_a_hole() {
    let square_with_hole = Path::new(10.0, 10.0)
        .move_to(0.0, 0.0)
        .line_to(10.0, 0.0)
        .line_to(10.0, 10.0)
        .line_to(0.0, 10.0)
        .close()
        .move_to(3.0, 3.0)
        .line_to(3.0, 7.0)
        .line_to(7.0, 7.0)
        .line_to(7.0, 3.0)
        .close();
    let (_, sp) = written(
        Shape::new(frame(), Geometry::Path(square_with_hole)).fill(Fill::solid(Color::rgb(0, 0xA0, 0xA0))),
    );
    assert_eq!(sp.all("a:path").len(), 1);
    assert_eq!(sp.all("a:moveTo").len(), 2);
    assert_eq!(
        sp.find("p:spPr").find("a:solidFill").find("a:srgbClr").at("val"),
        "00A0A0"
    );
    assert!(
        sp.find("a:ln").has("a:noFill"),
        "no stroke asked for: no line drawn"
    );
}

#[test]
fn a_stroke_keeps_width_colour_dash_cap_and_line_ends() {
    let line = Line::new(pt(6.0), Color::rgb(0, 0, 0))
        .dash(Dash::Dash)
        .cap(LineCap::Round)
        .head(LineEnd::new(LineEndKind::Triangle))
        .tail(LineEnd::new(LineEndKind::Oval));
    let (_, sp) = written(Shape::new(frame(), Geometry::Path(heart())).line(line));
    let ln = sp.find("a:ln");
    assert_eq!((ln.int("w"), ln.at("cap")), (6 * 12_700, "rnd"));
    assert_eq!(ln.find("a:prstDash").at("val"), "dash");
    assert_eq!(ln.find("a:headEnd").at("type"), "triangle");
    assert_eq!(ln.find("a:tailEnd").at("type"), "oval");
    assert_eq!(
        ln.child_names(),
        ["a:solidFill", "a:prstDash", "a:round", "a:headEnd", "a:tailEnd"]
    );
    let custom = written(
        Shape::rect(frame())
            .line(Line::new(pt(2.0), Color::rgb(0, 0, 0)).dash(Dash::Custom(vec![(3.0, 1.0)]))),
    )
    .1;
    let ds = custom.find("a:custDash").find("a:ds");
    assert_eq!((ds.at("d"), ds.at("sp")), ("300000", "100000"));
}

#[test]
fn shadows_and_reflections_are_effects_in_schema_order() {
    let shadow = Shadow::new(Color::rgb(0, 0, 0).with_alpha(0.5), pt(20.0), pt(20.0), 45.0);
    let (_, sp) = written(
        Shape::rect(frame())
            .shadow(shadow)
            .reflection(Reflection::new(0.5, 0.3)),
    );
    let effects = sp.find("a:effectLst");
    assert_eq!(effects.child_names(), ["a:outerShdw", "a:reflection"]);
    let sh = effects.find("a:outerShdw");
    assert_eq!(
        (sh.int("blurRad"), sh.int("dist"), sh.at("dir")),
        (20 * 12_700, 20 * 12_700, "2700000")
    );
    assert_eq!(sh.find("a:alpha").at("val"), "50000");
    let refl = effects.find("a:reflection");
    assert_eq!(
        (refl.at("stA"), refl.at("endPos"), refl.at("sy")),
        ("50000", "30000", "-100000")
    );
}

#[test]
fn opacity_fades_fill_line_and_shadow_and_rotation_is_kept() {
    let shape = Shape::rect(frame().rotated(30.0).flipped(true, false))
        .fill(Fill::solid(Color::rgb(255, 0, 0)))
        .line(Line::new(pt(1.0), Color::rgb(0, 0, 0).with_alpha(0.5)))
        .opacity(0.4);
    let (_, sp) = written(shape);
    let alphas: Vec<&str> = sp.all("a:alpha").iter().map(|a| a.at("val")).collect();
    assert_eq!(alphas, ["40000", "20000"]);
    let xfrm = sp.find("a:xfrm");
    assert_eq!((xfrm.at("rot"), xfrm.at("flipH")), ("1800000", "1"));
    assert_eq!(sp.find("a:prstGeom").at("prst"), "rect");
    assert_eq!(
        written(Shape::new(frame(), Geometry::Ellipse))
            .1
            .find("a:prstGeom")
            .at("prst"),
        "ellipse"
    );
}

#[test]
fn a_description_becomes_the_alternative_text() {
    let (_, sp) = written(Shape::rect(frame()).description("A red \"box\" & more"));
    assert_eq!(sp.find("p:cNvPr").at("descr"), "A red \"box\" & more");
}

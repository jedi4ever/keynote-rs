//! Fills of shapes: gradients (linear, radial) and pictures (stretched, tiled, cropped).
mod support;

use pptx_writer::{Color, Fill, GradientStop, PictureFill, Presentation, Shape, Slide, Transform};
use support::{png, pt, Element, Package};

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

#[test]
fn a_linear_gradient_keeps_its_stops_and_angle() {
    let stops = vec![
        GradientStop::new(0.0, Color::rgb(255, 0, 0)),
        GradientStop::new(1.0, Color::rgb(0, 0, 255).with_alpha(0.5)),
    ];
    let (_, sp) = written(Shape::rect(frame()).fill(Fill::linear(stops, 45.0)));
    let grad = sp.find("a:gradFill");
    let gs = grad.all("a:gs");
    assert_eq!((gs[0].at("pos"), gs[1].at("pos")), ("0", "100000"));
    assert_eq!(gs[1].find("a:alpha").at("val"), "50000");
    assert_eq!(grad.find("a:lin").at("ang"), "2700000");
    let radial =
        written(Shape::rect(frame()).fill(Fill::radial(vec![GradientStop::new(0.0, Color::rgb(1, 1, 1))]))).1;
    assert_eq!(radial.find("a:gradFill").find("a:path").at("path"), "circle");
    let turned = written(Shape::rect(frame()).fill(Fill::linear(vec![], -90.0))).1;
    assert_eq!(turned.find("a:lin").at("ang"), "16200000");
}

#[test]
fn a_picture_fill_is_stretched_tiled_or_cropped() {
    let image = png(8, 8, [0, 255, 0]);
    let (pkg, sp) = written(Shape::rect(frame()).fill(Fill::picture(image.clone())));
    let blip = sp.find("a:blipFill").find("a:blip");
    let rel = pkg.rel("ppt/slides/slide1.xml", blip.at("r:embed"));
    assert_eq!(
        (rel.kind.as_str(), pkg.content_type(&rel.target).unwrap()),
        ("image", "image/png".to_owned())
    );
    assert!(sp.find("a:blipFill").find("a:stretch").has("a:fillRect"));
    let tiled =
        written(Shape::rect(frame()).fill(Fill::Picture(PictureFill::new(image.clone()).tiled(0.5)))).1;
    let tile = tiled.find("a:tile");
    assert_eq!((tile.at("sx"), tile.at("sy")), ("50000", "50000"));
    let fit = PictureFill::new(image.clone())
        .inset(0.1, 0.0, 0.1, 0.0)
        .crop(0.0, 0.25, 0.0, 0.25)
        .opacity(0.5);
    let fitted = written(Shape::rect(frame()).fill(Fill::Picture(fit))).1;
    assert_eq!(fitted.find("a:fillRect").at("l"), "10000");
    assert_eq!(fitted.find("a:srcRect").at("t"), "25000");
    assert_eq!(fitted.find("a:alphaModFix").at("amt"), "50000");
}

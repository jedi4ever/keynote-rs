//! Keynote 1 object geometry and drawing order: shapes, lines, pictures and text boxes in
//! a slide's `drawables`, back to front (facts: `docs/format/apxl1.md`).

mod apxl1_deck;

use apxl1_deck::{master, open, slide, PLACEHOLDERS};
use keynote::{Fill, Frame, Layer, MediaKind, PathOp, PictureScale};

const THEME: &str = r#"<prototype-drawables>
  <shape stroke-color="0 0 0" opacity="1" stroke-width="2"><styles>
    <fill-style fill-type="image" image-data="tile.jpg" image-scale="tile"/><dash-style pattern="none"/>
    <shadow-style opacity="0" radius="0"/></styles></shape>
  <line opacity="1" stroke-color="g1" stroke-width="2"><styles><dash-style pattern="solid"/></styles></line>
  <textbox opacity="1"><content font-color="g1" font-size="32" font-name="GillSans"/></textbox>
</prototype-drawables>"#;

fn frame(x: f64, y: f64, width: f64, height: f64) -> Frame {
    Frame { x, y, width, height }
}

#[test]
fn shapes_place_their_path_with_the_transformation_and_take_theme_defaults() {
    let body = r#"<drawables><shape path="M 0 100 L 100 100 L 50 0 Z M 0 100" transformation="1 0 0 1 387 250">
      <styles><fill-style fill-type="color" fill-color="0.625797 1 0.133601"/></styles></shape>
      <shape path="M 0 0 L 100 0 L 100 100 L 0 100 Z" transformation="2 0 0 0.5 10 20"/></drawables>"#;
    let deck = open(
        THEME,
        &master(PLACEHOLDERS),
        &slide(body),
        &[("tile.jpg", b"\xff\xd8")],
    );
    let shapes = &deck.slides()[0].shapes;
    assert_eq!(shapes.len(), 2);
    assert_eq!(
        shapes[0].path,
        vec![
            PathOp::Move(387.0, 350.0),
            PathOp::Line(487.0, 350.0),
            PathOp::Line(437.0, 250.0),
            PathOp::Close
        ]
    );
    assert_eq!(shapes[0].frame, frame(387.0, 250.0, 100.0, 100.0));
    assert!(matches!(&shapes[0].fill, Some(Fill::Color(c)) if format!("{:.3}", c.red) == "0.626"));
    // Dash pattern `none` in the prototype: no outline.
    assert_eq!(shapes[0].stroke, None);
    assert_eq!(shapes[1].frame, frame(10.0, 20.0, 200.0, 50.0));
    assert_eq!(
        shapes[1].fill,
        Some(Fill::Image {
            entry: Some("tile.jpg".into()),
            tile: true,
            scale: PictureScale::Tile,
            size: None,
            asset: None,
            tint: None,
        })
    );
}

#[test]
fn lines_run_from_tail_to_head_with_the_prototype_stroke() {
    let body = r#"<drawables><line tail="125 131" head="648 131"/></drawables>"#;
    let deck = open(THEME, &master(PLACEHOLDERS), &slide(body), &[]);
    let line = &deck.slides()[0].shapes[0];
    assert_eq!(
        line.path,
        vec![PathOp::Move(125.0, 131.0), PathOp::Line(648.0, 131.0)]
    );
    let stroke = line.stroke.as_ref().unwrap();
    assert_eq!((stroke.width, stroke.color), (2.0, apxl1_deck::grey(1.0)));
    assert_eq!(line.fill, None);
}

#[test]
fn master_prototypes_win_over_the_theme_ones() {
    let prototypes = r#"<prototype-drawables><shape stroke-color="1 0 0" stroke-width="3"><styles>
      <fill-style fill-type="none"/><dash-style pattern="solid"/></styles></shape></prototype-drawables>"#;
    let body =
        r#"<drawables><shape path="M 0 0 L 10 0 L 10 10 Z" transformation="1 0 0 1 0 0"/></drawables>"#;
    let deck = open(
        THEME,
        &master(&format!("{PLACEHOLDERS}{prototypes}")),
        &slide(body),
        &[],
    );
    let shape = &deck.slides()[0].shapes[0];
    assert_eq!(shape.fill, None);
    let stroke = shape.stroke.as_ref().unwrap();
    assert_eq!(
        (stroke.width, stroke.color),
        (3.0, apxl1_deck::rgb(1.0, 0.0, 0.0))
    );
}

#[test]
fn pictures_are_their_natural_size_under_the_transformation() {
    let body = r#"<drawables><image image-data="photo.tif" natural-size="1024 768"
      transformation="0.78125 0 0 0.78125 10 20" opacity="0.5"/></drawables>"#;
    let deck = open(
        THEME,
        &master(PLACEHOLDERS),
        &slide(body),
        &[("photo.tif", b"II*\0")],
    );
    let media = &deck.slides()[0].media[0];
    assert_eq!(media.kind, MediaKind::Image);
    assert_eq!(media.entry.as_deref(), Some("photo.tif"));
    assert_eq!(media.frame, Some(frame(10.0, 20.0, 800.0, 600.0)));
    assert_eq!(media.opacity, Some(0.5));
}

#[test]
fn objects_are_drawn_in_stored_order_with_title_and_body_where_they_are_listed() {
    let body = r#"<drawables><title visibility="tracks-master"/>
      <shape path="M 0 0 L 10 0 L 10 10 Z" transformation="1 0 0 1 0 0"/>
      <body visibility="tracks-master"/>
      <textbox size="100 35" transformation="1 0 0 1 9.5 192.5"><content>box</content></textbox>
      <image image-data="photo.tif" natural-size="10 10"/></drawables>
      <bullets><bullet level="0"><content>Title</content></bullet><bullet level="1"><content>one</content></bullet></bullets>"#;
    let deck = open(
        THEME,
        &master(PLACEHOLDERS),
        &slide(body),
        &[("photo.tif", b"II*\0")],
    );
    let s = &deck.slides()[0];
    let text: Vec<_> = s.text.iter().map(|b| b.paragraphs.join("|")).collect();
    // Text keeps its stored order: text boxes, then the title, then the body.
    assert_eq!(text, vec!["box", "Title", "one"]);
    assert_eq!(
        s.order,
        vec![
            Layer::Text(1),
            Layer::Shape(0),
            Layer::Text(2),
            Layer::Text(0),
            Layer::Media(0)
        ]
    );
    assert_eq!(s.text[0].frame, Some(frame(9.5, 192.5, 100.0, 35.0)));
    assert_eq!(s.media[0].frame, Some(frame(0.0, 0.0, 10.0, 10.0)));
}

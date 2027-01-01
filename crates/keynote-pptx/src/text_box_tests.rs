use keynote::{Alignment, CharStyle, Frame, TextBlock, TextLayout, VerticalAlign};
use pptx_writer::{Anchor, Autofit, Fill, Item, Shape};

use super::{grows_with, text_box};
use crate::context::testing::with_context;

fn block(frame: Frame, alignment: Option<Alignment>, layout: Option<TextLayout>) -> TextBlock {
    let style = CharStyle {
        size: Some(20.0),
        ..CharStyle::default()
    };
    let p = keynote::Paragraph {
        runs: vec![keynote::Run {
            text: "Hello".into(),
            style,
            link: None,
            picture: None,
        }],
        alignment,
        ..keynote::Paragraph::default()
    };
    TextBlock {
        paragraphs: vec!["Hello".into()],
        styled: vec![p],
        frame: Some(frame),
        layout,
        ..TextBlock::default()
    }
}

fn frame(x: f64, y: f64, width: f64, height: f64) -> Frame {
    Frame { x, y, width, height }
}

fn shape(item: Option<Item>) -> Shape {
    match item {
        Some(Item::Shape(s)) => s,
        other => panic!("not a shape: {other:?}"),
    }
}

fn pt(v: pptx_writer::Emu) -> f64 {
    v.to_points()
}

#[test]
fn a_box_keeps_its_frame_insets_anchor_turn_and_text() {
    let layout = TextLayout {
        vertical: VerticalAlign::Bottom,
        insets: Some([4.0, 2.0, 4.0, 2.0]),
        ..TextLayout::default()
    };
    let mut b = block(frame(100.0, 50.0, 300.0, 80.0), None, Some(layout));
    b.rotation = 30.0;
    let s = shape(with_context(|cx| text_box(&b, None, cx)));
    let t = s.transform;
    assert_eq!(
        (pt(t.x), pt(t.y), pt(t.width), pt(t.height)),
        (100.0, 50.0, 300.0, 80.0)
    );
    assert_eq!(
        format!("{:.0}", t.rotation),
        "-30",
        "Keynote turns the other way round"
    );
    let body = s.text.unwrap();
    assert_eq!(
        (body.anchor, body.autofit, pt(body.insets.left)),
        (Anchor::Bottom, Autofit::None, 4.0)
    );
    assert_eq!(body.paragraphs[0].runs[0].text, "Hello");
    assert!(s.text_box);
}

#[test]
fn a_box_of_height_0_grows_around_its_top_by_vertical_alignment() {
    let middle = TextLayout {
        vertical: VerticalAlign::Middle,
        ..TextLayout::default()
    };
    let s = shape(with_context(|cx| {
        text_box(
            &block(frame(0.0, 500.0, 400.0, 0.0), None, Some(middle)),
            None,
            cx,
        )
    }));
    // One line of 20 points: 24 points tall, centred on y 500.
    assert_eq!((pt(s.transform.y), pt(s.transform.height)), (488.0, 24.0));
    assert_eq!(s.text.unwrap().autofit, Autofit::Shape);
}

#[test]
fn a_box_of_width_0_spans_the_slide_from_its_point_by_alignment() {
    let s = shape(with_context(|cx| {
        text_box(
            &block(frame(512.0, 10.0, 0.0, 0.0), Some(Alignment::Center), None),
            None,
            cx,
        )
    }));
    assert_eq!((pt(s.transform.x), pt(s.transform.width)), (0.0, 1024.0));
    let left = shape(with_context(|cx| {
        text_box(&block(frame(900.0, 10.0, 0.0, 0.0), None, None), None, cx)
    }));
    assert_eq!(
        pt(left.transform.x),
        900.0,
        "left-aligned text runs on to the right"
    );
}

#[test]
fn a_keynote_5_box_is_at_least_as_tall_as_its_text() {
    let mut b = block(frame(0.0, 0.0, 50.0, 10.0), None, None);
    b.styled[0].runs[0].text = "a".repeat(40);
    let s = shape(with_context(|cx| text_box(&b, None, cx)));
    assert!(pt(s.transform.height) > 10.0, "{:?}", s.transform);
    assert_eq!(pt(s.transform.y), 0.0, "it grows below its top");
}

#[test]
fn a_shape_of_height_0_before_its_text_paints_the_grown_box() {
    let blue = keynote::Color {
        blue: 1.0,
        alpha: 1.0,
        ..keynote::Color::default()
    };
    let band = keynote::Shape {
        frame: frame(0.0, 0.0, 1024.0, 0.0),
        path: Vec::new(),
        fill: Some(keynote::Fill::Color(blue)),
        stroke: None,
        opacity: None,
        shadow: None,
        reflection: None,
        info: keynote::ObjectInfo::default(),
        kind: "rectangle",
    };
    let title = block(frame(0.0, 0.0, 1024.0, 0.0), None, Some(TextLayout::default()));
    assert!(grows_with(&band, Some(&title)));
    assert!(!grows_with(
        &keynote::Shape {
            fill: None,
            ..band.clone()
        },
        Some(&title)
    ));
    let s = shape(with_context(|cx| text_box(&title, Some(&band), cx)));
    assert!(matches!(s.fill, Fill::Solid(c) if c.blue == 255));
    assert!(pt(s.transform.height) > 0.0);
}

#[test]
fn a_shrinking_box_stores_the_scale_its_text_fits_at() {
    let shrink = TextLayout {
        shrink_to_fit: true,
        insets: Some([0.0; 4]),
        ..TextLayout::default()
    };
    let mut b = block(frame(0.0, 0.0, 400.0, 12.0), None, Some(shrink));
    b.styled.push(b.styled[0].clone());
    let body = shape(with_context(|cx| text_box(&b, None, cx))).text.unwrap();
    // Two lines of 24 points in a 12-point box: a quarter of the size.
    assert_eq!(
        (body.autofit, format!("{:.2}", body.font_scale)),
        (Autofit::Shrink, "0.25".into())
    );
}

#[test]
fn an_empty_box_shows_nothing() {
    let mut b = block(frame(0.0, 0.0, 10.0, 10.0), None, None);
    b.styled.clear();
    assert!(with_context(|cx| text_box(&b, None, cx)).is_none());
}

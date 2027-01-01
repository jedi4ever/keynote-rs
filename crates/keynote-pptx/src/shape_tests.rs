use keynote::{Color, Fill as KFill, Frame, LineEnd, ObjectInfo, PathOp, Stroke};
use pptx_writer::{Fill, Geometry, Item, PathOp as Op};

use super::shape;
use crate::context::testing::with_context;

fn black() -> Color {
    Color {
        alpha: 1.0,
        ..Color::default()
    }
}

fn keynote_shape(path: Vec<PathOp>) -> keynote::Shape {
    keynote::Shape {
        frame: Frame {
            x: 0.0,
            y: 0.0,
            width: 0.0,
            height: 0.0,
        },
        path,
        fill: None,
        stroke: None,
        opacity: None,
        shadow: None,
        reflection: None,
        info: ObjectInfo::default(),
        kind: "bezier",
    }
}

fn shapes(items: &[Item]) -> Vec<&pptx_writer::Shape> {
    items
        .iter()
        .filter_map(|i| if let Item::Shape(s) = i { Some(s) } else { None })
        .collect()
}

#[test]
fn a_curved_path_sits_in_its_bounding_box_with_its_curves() {
    let mut s = keynote_shape(vec![
        PathOp::Move(100.0, 100.0),
        PathOp::Curve(100.0, 50.0, 200.0, 50.0, 200.0, 100.0),
        PathOp::Line(150.0, 200.0),
        PathOp::Close,
    ]);
    s.fill = Some(KFill::Color(Color {
        red: 1.0,
        alpha: 1.0,
        ..Color::default()
    }));
    s.opacity = Some(0.5);
    s.info.description = Some("a drop".into());
    let items = with_context(|cx| shape(&s, cx));
    let out = shapes(&items)[0];
    let t = out.transform;
    assert_eq!(
        (
            t.x.to_points(),
            t.y.to_points(),
            t.width.to_points(),
            t.height.to_points()
        ),
        (100.0, 50.0, 100.0, 150.0)
    );
    let Geometry::Path(path) = &out.geometry else {
        panic!()
    };
    assert_eq!(path.ops[0], Op::MoveTo(0.0, 50.0));
    assert_eq!(path.ops[1], Op::CubicTo(0.0, 0.0, 100.0, 0.0, 100.0, 50.0));
    assert_eq!(path.ops[3], Op::Close);
    assert!(matches!(out.fill, Fill::Solid(c) if c.red == 255));
    assert_eq!((out.opacity, out.description.as_deref()), (0.5, Some("a drop")));
}

#[test]
fn line_ends_are_shapes_of_their_own_placed_as_the_model_says() {
    let arrow = LineEnd {
        path: vec![
            PathOp::Move(0.0, 0.0),
            PathOp::Line(2.0, 4.0),
            PathOp::Line(-2.0, 4.0),
            PathOp::Close,
        ],
        end_point: (0.0, 0.0),
        filled: true,
        name: Some("filled arrow".into()),
    };
    let mut s = keynote_shape(vec![PathOp::Move(0.0, 10.0), PathOp::Line(100.0, 10.0)]);
    s.stroke = Some(Stroke {
        color: black(),
        width: 2.0,
        dashes: vec![],
        round: false,
        start: None,
        end: Some(arrow),
    });
    let items = with_context(|cx| shape(&s, cx));
    let all = shapes(&items);
    assert_eq!(all.len(), 2);
    assert_eq!(all[0].line.as_ref().unwrap().width.get(), 2 * 12_700);
    assert!(
        matches!(all[1].fill, Fill::Solid(_)),
        "a filled mark is painted in the line's colour"
    );
    let mark = all[1].transform;
    assert!(
        mark.x.to_points() > 90.0,
        "the mark sits at the line's end: {mark:?}"
    );
}

#[test]
fn a_path_without_points_is_nothing() {
    assert_eq!(
        with_context(|cx| shape(&keynote_shape(vec![PathOp::Close]), cx)).len(),
        0
    );
}

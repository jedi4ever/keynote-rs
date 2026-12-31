//! Keynote 6+ connection lines (type 3009): a shape whose path source (field 7) holds three
//! points; the line is the curve from the first to the last that passes through the middle.

use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};
use keynote::{open_bytes, PathOp};

fn reference(id: u64) -> ProtoWriter {
    let mut r = ProtoWriter::new();
    r.varint(1, id);
    r
}

fn pair(a: f32, b: f32) -> ProtoWriter {
    let mut p = ProtoWriter::new();
    p.fixed32(1, a.to_bits()).fixed32(2, b.to_bits());
    p
}

/// A deck with one connection line at (10, 20) through `points`, in a frame of `size`.
fn deck(points: [(f32, f32); 3], size: (f32, f32)) -> keynote::Presentation {
    let mut w = IwaWriter::new();
    let mut add = |id: u64, type_id: u32, payload: &ProtoWriter| {
        w.object(&ArchiveSpec {
            identifier: id,
            messages: vec![(type_id, payload.finish())],
            references: vec![],
        });
    };
    add(1, 1, ProtoWriter::new().message(2, &reference(2)));
    add(
        2,
        2,
        ProtoWriter::new().message(3, ProtoWriter::new().message(2, &reference(3))),
    );
    add(3, 4, ProtoWriter::new().message(2, &reference(10)));
    add(10, 5, ProtoWriter::new().message(7, &reference(20)));
    let mut path = ProtoWriter::new();
    for (kind, (x, y)) in [1, 2, 2].into_iter().zip(points) {
        path.message(1, ProtoWriter::new().varint(1, kind).message(2, &pair(x, y)));
    }
    let mut bezier = ProtoWriter::new();
    bezier.message(2, &pair(100.0, 100.0)).message(3, &path);
    let mut source = ProtoWriter::new();
    source.message(7, ProtoWriter::new().message(1, &bezier).varint(2, 0));
    let mut geometry = ProtoWriter::new();
    geometry
        .message(1, &pair(10.0, 20.0))
        .message(2, &pair(size.0, size.1))
        .varint(3, 3);
    let mut inner = ProtoWriter::new();
    inner
        .message(1, ProtoWriter::new().message(1, &geometry))
        .message(2, &reference(90))
        .message(3, &source);
    add(20, 3009, ProtoWriter::new().message(1, &inner));
    let mut stroke = ProtoWriter::new();
    let mut black = ProtoWriter::new();
    black
        .varint(1, 1)
        .fixed32(3, 0)
        .fixed32(4, 0)
        .fixed32(5, 0)
        .fixed32(6, 1f32.to_bits());
    stroke
        .message(1, &black)
        .fixed32(2, 2f32.to_bits())
        .message(6, ProtoWriter::new().varint(1, 1));
    add(
        90,
        2025,
        ProtoWriter::new().message(
            1,
            ProtoWriter::new().message(11, ProtoWriter::new().message(2, &stroke)),
        ),
    );
    open_bytes(zip_package(&[("Index/Document.iwa", &w.finish())], false)).unwrap()
}

/// The point of a cubic curve from `from` at `t`.
fn at(from: (f64, f64), op: &PathOp, t: f64) -> (f64, f64) {
    let PathOp::Curve(ax, ay, bx, by, x, y) = *op else {
        panic!("not a curve: {op:?}")
    };
    let u = 1.0 - t;
    let mix = |p0: f64, p1: f64, p2: f64, p3: f64| {
        u * u * u * p0 + 3.0 * u * u * t * p1 + 3.0 * u * t * t * p2 + t * t * t * p3
    };
    (mix(from.0, ax, bx, x), mix(from.1, ay, by, y))
}

#[test]
fn a_connection_line_is_drawn_with_its_stroke() {
    let deck = deck([(0.0, 100.0), (50.0, 50.0), (100.0, 0.0)], (100.0, 100.0));
    let shapes = &deck.slides()[0].shapes;
    assert_eq!(shapes.len(), 1, "the connection line is a shape of the slide");
    assert_eq!(shapes[0].stroke.as_ref().map(|s| s.width), Some(2.0));
    assert_eq!(shapes[0].path[0], PathOp::Move(10.0, 120.0));
    let middle = at((10.0, 120.0), &shapes[0].path[1], 0.5);
    assert!(
        (middle.0 - 60.0).abs() < 1e-6 && (middle.1 - 70.0).abs() < 1e-6,
        "{middle:?}"
    );
}

#[test]
fn the_curve_passes_through_the_middle_point_and_its_bounds_fill_the_frame() {
    // The curve through (433.6, 157.3) overshoots that point: its bounds are 165.2 high,
    // the frame Keynote stores for it.
    let points = [(0.0, 113.027_93), (433.633_76, 157.259_58), (883.078_7, 0.0)];
    let deck = deck(points, (883.078_7, 165.185_06));
    let path = &deck.slides()[0].shapes[0].path;
    assert_eq!(path.len(), 2);
    let PathOp::Move(x0, y0) = path[0] else { panic!() };
    let middle = at((x0, y0), &path[1], 0.5);
    assert!((middle.0 - 443.633_76).abs() < 0.01, "{middle:?}");
    assert!((middle.1 - 177.259_58).abs() < 0.01, "{middle:?}");
    let lowest = (0..=100)
        .map(|i| at((x0, y0), &path[1], f64::from(i) / 100.0).1)
        .fold(0.0, f64::max);
    assert!((lowest - 185.185).abs() < 0.05, "{lowest}");
}

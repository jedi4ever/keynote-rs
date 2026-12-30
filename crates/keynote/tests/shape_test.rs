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

fn color(r: f32, g: f32, b: f32) -> ProtoWriter {
    let mut c = ProtoWriter::new();
    c.varint(1, 1)
        .fixed32(3, r.to_bits())
        .fixed32(4, g.to_bits())
        .fixed32(5, b.to_bits())
        .fixed32(6, 1f32.to_bits());
    c
}

/// A shape at (x, y) of `w` x `h`, turned `degrees`, with style 90 and path source `source`.
fn shape(x: f32, y: f32, w: f32, h: f32, degrees: f32, source: &ProtoWriter) -> ProtoWriter {
    let mut geometry = ProtoWriter::new();
    geometry
        .message(1, &pair(x, y))
        .message(2, &pair(w, h))
        .varint(3, 3)
        .fixed32(4, degrees.to_bits());
    let mut drawable = ProtoWriter::new();
    drawable.message(1, &geometry);
    let mut inner = ProtoWriter::new();
    inner
        .message(1, &drawable)
        .message(2, &reference(90))
        .message(3, source);
    let mut outer = ProtoWriter::new();
    outer.message(1, &inner);
    outer
}

#[test]
fn iwa_shapes_are_placed_scaled_and_turned_with_their_style_paint() {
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
    add(
        10,
        5,
        ProtoWriter::new()
            .message(7, &reference(20))
            .message(7, &reference(21)),
    );
    // A bezier triangle drawn in 10 x 10, shown at 100 x 50.
    let mut path = ProtoWriter::new();
    for (kind, point) in [
        (1, Some((0.0, 0.0))),
        (2, Some((10.0, 0.0))),
        (2, Some((0.0, 10.0))),
        (5, None),
    ] {
        let mut element = ProtoWriter::new();
        element.varint(1, kind);
        if let Some((x, y)) = point {
            element.message(2, &pair(x, y));
        }
        path.message(1, &element);
    }
    let mut bezier = ProtoWriter::new();
    bezier.message(2, &pair(10.0, 10.0)).message(3, &path);
    add(
        20,
        2011,
        &shape(
            100.0,
            200.0,
            100.0,
            50.0,
            0.0,
            ProtoWriter::new().message(5, &bezier),
        ),
    );
    // A right arrow (point path type 1, head 20, shaft inset 0.25) turned 90 degrees.
    let mut arrow = ProtoWriter::new();
    arrow
        .varint(1, 1)
        .message(2, &pair(20.0, 0.25))
        .message(3, &pair(100.0, 100.0));
    add(
        21,
        2011,
        &shape(
            0.0,
            0.0,
            100.0,
            100.0,
            90.0,
            ProtoWriter::new().message(3, &arrow),
        ),
    );
    // Style: red fill, 2 pt solid blue line.
    let mut stroke = ProtoWriter::new();
    stroke
        .message(1, &color(0.0, 0.0, 1.0))
        .fixed32(2, 2f32.to_bits())
        .message(6, ProtoWriter::new().varint(1, 1));
    let mut props = ProtoWriter::new();
    props
        .message(1, ProtoWriter::new().message(1, &color(1.0, 0.0, 0.0)))
        .message(2, &stroke);
    add(
        90,
        2025,
        ProtoWriter::new().message(1, ProtoWriter::new().message(11, &props)),
    );
    let deck = open_bytes(zip_package(&[("Index/Document.iwa", &w.finish())], false)).unwrap();
    let shapes = &deck.slides()[0].shapes;
    assert_eq!(shapes.len(), 2);
    assert_eq!(
        &shapes[0].path[..3],
        &[
            PathOp::Move(100.0, 200.0),
            PathOp::Line(200.0, 200.0),
            PathOp::Line(100.0, 250.0)
        ]
    );
    assert_eq!(shapes[0].stroke.as_ref().map(|s| s.width), Some(2.0));
    assert!(shapes[0].fill.is_some());
    // Turned 90 degrees counter-clockwise: the tip (100, 50) ends up at the top (50, 0).
    let tip = shapes[1].path.iter().find_map(|op| match *op {
        PathOp::Line(x, y) if y < 1.0 && (x - 50.0).abs() < 1.0 => Some((x, y)),
        _ => None,
    });
    assert!(tip.is_some(), "{:?}", shapes[1].path);
}

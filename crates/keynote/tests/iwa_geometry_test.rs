use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};
use keynote::{open_bytes, Frame};

fn frames(deck: &keynote::Presentation) -> Vec<Option<Frame>> {
    deck.slides()[0].text.iter().map(|b| b.frame).collect()
}

#[allow(clippy::unnecessary_wraps)] // compared with `Option<Frame>` fields
fn frame(x: f64, y: f64, width: f64, height: f64) -> Option<Frame> {
    Some(Frame { x, y, width, height })
}

#[test]
fn iwa_frames_nest_shape_drawable_geometry_and_add_group_positions() {
    let reference = |id: u64| {
        let mut r = ProtoWriter::new();
        r.varint(1, id);
        r
    };
    let geometry = |x: f32, y: f32, width: f32, height: f32| {
        let mut position = ProtoWriter::new();
        position.fixed32(1, x.to_bits()).fixed32(2, y.to_bits());
        let mut size = ProtoWriter::new();
        size.fixed32(1, width.to_bits()).fixed32(2, height.to_bits());
        let mut geometry = ProtoWriter::new();
        geometry.message(1, &position).message(2, &size);
        let mut drawable = ProtoWriter::new();
        drawable.message(1, &geometry);
        drawable
    };
    let mut w = IwaWriter::new();
    let mut add = |id: u64, type_id: u32, payload: &ProtoWriter| {
        w.object(&ArchiveSpec {
            identifier: id,
            messages: vec![(type_id, payload.finish())],
            references: vec![],
        });
    };
    add(1, 1, ProtoWriter::new().message(2, &reference(2)));
    let mut tree = ProtoWriter::new();
    tree.message(2, &reference(3));
    add(2, 2, ProtoWriter::new().message(3, &tree));
    add(3, 4, ProtoWriter::new().message(2, &reference(10)));
    add(
        10,
        5,
        ProtoWriter::new()
            .message(7, &reference(20))
            .message(7, &reference(30)),
    );
    // A text shape: field 1 = shape {1: drawable {1: geometry}}, field 2 = storage.
    let mut shape = ProtoWriter::new();
    shape.message(1, &geometry(100.0, 129.0, 824.0, 260.0));
    add(
        20,
        2011,
        ProtoWriter::new().message(1, &shape).message(2, &reference(21)),
    );
    add(21, 2001, ProtoWriter::new().string(3, "free"));
    // A group at (40, 30) holding a shape at (5, 6), relative to the group.
    add(
        30,
        3008,
        ProtoWriter::new()
            .message(1, &geometry(40.0, 30.0, 300.0, 200.0))
            .message(2, &reference(31)),
    );
    let mut inner = ProtoWriter::new();
    inner.message(1, &geometry(5.0, 6.0, 50.0, 20.0));
    add(
        31,
        2011,
        ProtoWriter::new().message(1, &inner).message(2, &reference(32)),
    );
    add(32, 2001, ProtoWriter::new().string(3, "grouped"));
    let deck = open_bytes(zip_package(&[("Index/Document.iwa", &w.finish())], false)).unwrap();
    assert_eq!(
        frames(&deck),
        vec![frame(100.0, 129.0, 824.0, 260.0), frame(45.0, 36.0, 50.0, 20.0)]
    );
}

use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};
use keynote::open_bytes;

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

/// A 200 x 100 shape with an unpainted style; `text_box` sets shape field 6.
fn shape(text_box: u64) -> ProtoWriter {
    let mut geometry = ProtoWriter::new();
    geometry
        .message(1, &pair(10.0, 20.0))
        .message(2, &pair(200.0, 100.0))
        .varint(3, 3);
    let mut inner = ProtoWriter::new();
    inner
        .message(1, ProtoWriter::new().message(1, &geometry))
        .message(2, &reference(90));
    let mut outer = ProtoWriter::new();
    outer.message(1, &inner).varint(6, text_box);
    outer
}

#[test]
fn unpainted_iwa_text_boxes_are_not_shapes_but_unpainted_shapes_are() {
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
    add(20, 2011, &shape(1));
    add(21, 2011, &shape(0));
    add(
        90,
        2025,
        ProtoWriter::new().message(1, ProtoWriter::new().message(11, &ProtoWriter::new())),
    );
    let deck = open_bytes(zip_package(&[("Index/Document.iwa", &w.finish())], false)).unwrap();
    assert_eq!(deck.slides()[0].shapes.len(), 1);
}

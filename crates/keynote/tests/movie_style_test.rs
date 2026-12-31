//! A movie's style (opacity, shadow) hangs off movie field 19, not field 3 as on pictures
//! (field 3 of a movie is its start time).

use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};
use keynote::{open_bytes, MediaKind};

fn reference(id: u64) -> ProtoWriter {
    let mut w = ProtoWriter::new();
    w.varint(1, id);
    w
}

fn pair(a: f32, b: f32) -> ProtoWriter {
    let mut w = ProtoWriter::new();
    w.fixed32(1, a.to_bits()).fixed32(2, b.to_bits());
    w
}

#[test]
fn a_movie_takes_its_opacity_from_the_style_in_field_19() {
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
    add(10, 5, ProtoWriter::new().message(7, &reference(30)));
    let mut geometry = ProtoWriter::new();
    geometry
        .message(1, &pair(10.0, 20.0))
        .message(2, &pair(320.0, 240.0));
    let mut movie = ProtoWriter::new();
    movie
        .message(1, ProtoWriter::new().message(1, &geometry))
        .fixed32(3, 0.0_f32.to_bits())
        .message(14, &reference(131))
        .message(19, &reference(50));
    add(30, 3007, &movie);
    let mut properties = ProtoWriter::new();
    properties.fixed32(2, 0.5_f32.to_bits());
    add(50, 3016, ProtoWriter::new().message(11, &properties));
    let mut clip = ProtoWriter::new();
    clip.varint(1, 131)
        .string(3, "clip.mov")
        .string(4, "clip-131.mov");
    add(40, 11006, ProtoWriter::new().message(4, &clip));
    let iwa = w.finish();
    let deck = open_bytes(zip_package(
        &[("Index/Document.iwa", &iwa), ("Data/clip-131.mov", b"mov")],
        false,
    ))
    .unwrap();
    let media = &deck.slides()[0].media[0];
    assert_eq!((media.kind, media.opacity), (MediaKind::Movie, Some(0.5)));
}

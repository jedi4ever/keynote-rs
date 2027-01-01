//! A Keynote 6+ slide style that stores "no fill" (`docs/format/keynote-iwa.md`, "Fills").

use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};
use keynote::{open_bytes, Color, Fill};

fn reference(id: u64) -> ProtoWriter {
    let mut r = ProtoWriter::new();
    r.varint(1, id);
    r
}

/// A slide whose own style stores an empty fill over a white parent style shows black.
#[test]
fn a_slide_style_with_an_empty_fill_shows_black_not_its_parents_fill() {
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
    add(10, 5, ProtoWriter::new().message(1, &reference(20)));
    // Style 20: parent 21 (field 1 -> 3), properties with an empty fill message.
    let mut own = ProtoWriter::new();
    own.message(1, ProtoWriter::new().message(3, &reference(21)))
        .message(11, ProtoWriter::new().message(1, &ProtoWriter::new()));
    add(20, 9, &own);
    let mut white = ProtoWriter::new();
    white
        .varint(1, 1)
        .fixed32(3, 1f32.to_bits())
        .fixed32(4, 1f32.to_bits())
        .fixed32(5, 1f32.to_bits())
        .fixed32(6, 1f32.to_bits());
    let mut parent = ProtoWriter::new();
    parent.message(
        11,
        ProtoWriter::new().message(1, ProtoWriter::new().message(1, &white)),
    );
    add(21, 9, &parent);
    let deck = open_bytes(zip_package(&[("Index/Document.iwa", &w.finish())], false)).unwrap();
    let black = Color {
        alpha: 1.0,
        ..Color::default()
    };
    assert_eq!(deck.slides()[0].background, Some(Fill::Color(black)));
}

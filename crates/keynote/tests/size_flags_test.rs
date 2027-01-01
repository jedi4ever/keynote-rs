//! A text shape's geometry flags say which of its stored sizes hold: 1 the width, 2 the
//! height. Where one does not, the box is as wide (tall) as its text and its stored
//! position is the point the text is aligned around, whatever size is stored beside it.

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

/// A text shape at (512, 358) storing 910 x 309 with geometry `flags`, text in `storage`.
fn shape(flags: Option<u64>, storage: u64) -> ProtoWriter {
    let mut geometry = ProtoWriter::new();
    geometry
        .message(1, &pair(512.0, 358.0))
        .message(2, &pair(910.0, 309.0));
    if let Some(flags) = flags {
        geometry.varint(3, flags);
    }
    let mut inner = ProtoWriter::new();
    inner.message(1, ProtoWriter::new().message(1, &geometry));
    let mut outer = ProtoWriter::new();
    outer.message(1, &inner).message(2, &reference(storage));
    outer
}

#[test]
fn a_size_the_flags_do_not_vouch_for_is_the_texts_own() {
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
    let mut slide = ProtoWriter::new();
    let cases = [Some(0), Some(1), Some(2), Some(3), Some(7), None];
    for (i, flags) in (0u64..).zip(cases) {
        slide.message(7, &reference(20 + i));
        add(20 + i, 2011, &shape(flags, 40 + i));
        add(40 + i, 2001, ProtoWriter::new().string(3, "text\n"));
    }
    add(10, 5, &slide);
    let deck = open_bytes(zip_package(&[("Index/Document.iwa", &w.finish())], false)).unwrap();
    let sizes: Vec<(f64, f64)> = deck.slides()[0]
        .text
        .iter()
        .map(|block| {
            let frame = block.frame.unwrap();
            assert_eq!((frame.x, frame.y), (512.0, 358.0));
            (frame.width, frame.height)
        })
        .collect();
    assert_eq!(
        sizes,
        [
            (0.0, 0.0),
            (910.0, 0.0),
            (0.0, 309.0),
            (910.0, 309.0),
            (910.0, 309.0),
            (910.0, 309.0)
        ]
    );
}

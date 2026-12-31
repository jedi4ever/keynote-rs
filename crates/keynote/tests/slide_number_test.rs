//! Slide numbers (Keynote 6+): a text storage's attachment table (field 9, `{1: index, 2:
//! object}`) puts a slide-number field (2043) at an object anchor (U+FFFC). It shows the
//! slide's number in the show; skipped slides are not numbered (Keynote User Guide, "Show
//! or hide slide numbers": "Skipped slides aren't numbered").

use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};
use keynote::open_bytes;

fn reference(id: u64) -> ProtoWriter {
    let mut r = ProtoWriter::new();
    r.varint(1, id);
    r
}

fn pair(a: f32, b: f32) -> ProtoWriter {
    let mut w = ProtoWriter::new();
    w.fixed32(1, a.to_bits()).fixed32(2, b.to_bits());
    w
}

/// Three slides (the second skipped), each with a slide-number placeholder (type 7, kind
/// field 2 = 1) whose storage is `Slide <anchor>` with the anchor at index 6.
fn deck() -> keynote::Presentation {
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
    for node in [3, 4, 5] {
        tree.message(2, &reference(node));
    }
    add(2, 2, ProtoWriter::new().message(3, &tree));
    for (node, slide, skipped) in [(3, 10, 0), (4, 11, 1), (5, 12, 0)] {
        add(
            node,
            4,
            ProtoWriter::new()
                .message(2, &reference(slide))
                .varint(4, skipped),
        );
        let placeholder = slide + 10;
        add(
            slide,
            5,
            ProtoWriter::new()
                .message(7, &reference(placeholder))
                .message(20, &reference(placeholder)),
        );
        let mut geometry = ProtoWriter::new();
        geometry
            .message(1, &pair(960.0, 1048.0))
            .message(2, &pair(0.0, 0.0));
        let mut inner = ProtoWriter::new();
        inner.message(1, ProtoWriter::new().message(1, &geometry));
        let storage = placeholder + 10;
        let mut shape = ProtoWriter::new();
        shape.message(1, &inner).message(2, &reference(storage));
        add(placeholder, 7, ProtoWriter::new().message(1, &shape).varint(2, 1));
        let mut entry = ProtoWriter::new();
        entry.varint(1, 6).message(2, &reference(99));
        add(
            storage,
            2001,
            ProtoWriter::new()
                .string(3, "Slide \u{fffc}")
                .message(9, ProtoWriter::new().message(1, &entry)),
        );
    }
    add(99, 2043, ProtoWriter::new().string(4, "decimal"));
    open_bytes(zip_package(&[("Index/Document.iwa", &w.finish())], false)).unwrap()
}

#[test]
fn slide_number_fields_show_the_number_skipped_slides_do_not_count() {
    let deck = deck();
    let text: Vec<String> = deck
        .slides()
        .iter()
        .map(|s| s.text.iter().flat_map(|b| b.paragraphs.clone()).collect())
        .collect();
    assert_eq!(text, vec!["Slide 1", "Slide ", "Slide 2"]);
    let numbers: Vec<Option<usize>> = (0..3).map(|i| deck.slide_number(i)).collect();
    assert_eq!(numbers, vec![Some(1), None, Some(2)]);
    let styled = &deck.slides()[2].text[0].styled[0];
    assert_eq!(styled.text(), "Slide 2", "the styled runs carry the number too");
}

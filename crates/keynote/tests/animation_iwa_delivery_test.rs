//! Keynote 6+ text delivery names and chunk positions (facts: `docs/format/keynote-iwa.md`,
//! "Transitions and builds").

use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};
use keynote::{open_bytes, Chunk, Delivery, Trigger};

fn reference(id: u64) -> ProtoWriter {
    let mut r = ProtoWriter::new();
    r.varint(1, id);
    r
}

/// One slide with a movie (20) and one build (30) delivered as `delivery`, played by two
/// chunks (40 on click, 41 automatic after it).
fn deck(delivery: &str) -> keynote::Presentation {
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
    slide.message(7, &reference(20)).message(2, &reference(30));
    slide.message(43, &reference(40)).message(43, &reference(41));
    add(10, 5, &slide);
    add(20, 3007, ProtoWriter::new().varint(24, 0));
    let mut style = ProtoWriter::new();
    style.string(1, "In").string(2, "apple:dissolve");
    let mut attributes = ProtoWriter::new();
    attributes.message(18, &style);
    let mut build = ProtoWriter::new();
    build
        .message(1, &reference(20))
        .string(2, delivery)
        .message(4, &attributes);
    add(30, 8, &build);
    for (id, automatic) in [(40, 0), (41, 1)] {
        let mut chunk = ProtoWriter::new();
        chunk.message(1, &reference(30)).varint(5, automatic).varint(6, 1);
        add(id, 153, &chunk);
    }
    open_bytes(zip_package(&[("Index/Document.iwa", &w.finish())], false)).unwrap()
}

#[test]
fn delivery_names_cover_bullets_groups_and_highlighting() {
    let delivery = |name: &str| deck(name).slides()[0].builds[0].delivery.clone();
    assert_eq!(delivery("By Paragraph"), Delivery::ByParagraph);
    assert_eq!(delivery("By Bullet"), Delivery::ByBullet);
    assert_eq!(delivery("By Bullet Group"), Delivery::ByBulletGroup);
    assert_eq!(delivery("By Highlighted Bullet"), Delivery::ByHighlightedBullet);
    assert_eq!(delivery("By Word"), Delivery::Other("By Word".to_owned()));
}

#[test]
fn chunks_of_one_build_are_numbered_in_play_order() {
    let deck = deck("By Bullet");
    let got: Vec<_> = deck.slides()[0]
        .builds
        .iter()
        .map(|b| (b.chunk, b.trigger))
        .collect();
    assert_eq!(
        got,
        vec![
            (Some(Chunk { index: 0, count: 2 }), Trigger::OnClick),
            (Some(Chunk { index: 1, count: 2 }), Trigger::AfterPrevious),
        ]
    );
}

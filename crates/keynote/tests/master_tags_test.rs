//! Keynote 6+ master objects named in master field 28 (`{1: tag, 2: object}`) are object
//! placeholders: slides made from the master carry their own copy, so the master's own
//! object is never drawn on slides (downloaded decks: Keynote's thumbnails show none).

use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};
use keynote::open_bytes;

fn reference(id: u64) -> ProtoWriter {
    let mut r = ProtoWriter::new();
    r.varint(1, id);
    r
}

fn tag(name: &str, id: u64) -> ProtoWriter {
    let mut t = ProtoWriter::new();
    t.string(1, name).message(2, &reference(id));
    t
}

#[test]
fn tagged_master_objects_are_not_drawn_on_slides() {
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
    add(
        2,
        2,
        ProtoWriter::new().message(2, &reference(30)).message(3, &tree),
    );
    add(3, 4, ProtoWriter::new().message(2, &reference(10)));
    add(10, 5, ProtoWriter::new().message(17, &reference(40)));
    add(30, 10, ProtoWriter::new().message(2, &reference(31)));
    add(31, 4, ProtoWriter::new().message(2, &reference(40)));
    // Three master pictures marked as decoration (field 7 = 1): the first and the movie
    // are tagged in master field 28, the second is not.
    add(
        40,
        5,
        ProtoWriter::new()
            .message(7, &reference(50))
            .message(7, &reference(51))
            .message(7, &reference(52))
            .message(28, &tag("Media", 50))
            .message(28, &tag("Movie", 52)),
    );
    for id in [50, 51] {
        let mut picture = ProtoWriter::new();
        picture.varint(7, 1);
        add(id, 3005, &picture);
    }
    add(52, 3007, &ProtoWriter::new());
    let deck = open_bytes(zip_package(&[("Index/Document.iwa", &w.finish())], false)).unwrap();
    assert_eq!(
        deck.masters()[0].media.len(),
        1,
        "only the untagged picture is drawn"
    );
}

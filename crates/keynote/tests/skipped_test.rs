use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};
use keynote::open_bytes;

fn reference(id: u64) -> ProtoWriter {
    let mut r = ProtoWriter::new();
    r.varint(1, id);
    r
}

#[test]
fn iwa_slide_nodes_with_field_4_set_are_skipped() {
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
    tree.message(2, &reference(3)).message(2, &reference(4));
    add(2, 2, ProtoWriter::new().message(3, &tree));
    add(3, 4, ProtoWriter::new().message(2, &reference(10)).varint(4, 0));
    add(4, 4, ProtoWriter::new().message(2, &reference(11)).varint(4, 1));
    add(10, 5, &ProtoWriter::new());
    add(11, 5, &ProtoWriter::new());
    let deck = open_bytes(zip_package(&[("Index/Document.iwa", &w.finish())], false)).unwrap();
    let skipped: Vec<bool> = deck.slides().iter().map(|s| s.skipped).collect();
    assert_eq!(skipped, vec![false, true]);
}

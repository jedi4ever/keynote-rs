//! Slide groups (ADR 0044): the outline level of each slide in the slide navigator.

use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};
use keynote::open_bytes;

fn depths(bytes: Vec<u8>) -> Vec<u32> {
    open_bytes(bytes)
        .unwrap()
        .slides()
        .iter()
        .map(|s| s.depth)
        .collect()
}

#[test]
fn keynote_2_5_stores_the_depth_on_each_slide() {
    let xml = br#"<key:presentation xmlns:key="k" xmlns:sfa="a"><key:slide-list>
      <key:slide sfa:ID="a" key:depth="0"/><key:slide sfa:ID="b" key:depth="1"/>
      <key:slide sfa:ID="c" key:depth="2"/><key:slide sfa:ID="d"/>
      </key:slide-list></key:presentation>"#;
    assert_eq!(
        depths(zip_package(&[("index.apxl", xml)], false)),
        vec![0, 1, 2, 0]
    );
}

fn reference(id: u64) -> ProtoWriter {
    let mut r = ProtoWriter::new();
    r.varint(1, id);
    r
}

/// A slide node: id, slide, children, level (field 21).
type Node<'a> = (u64, Option<u64>, &'a [u64], Option<u64>);

/// Document 1 -> show 2 -> `tree`; nodes as `Node`.
fn iwa(tree: &ProtoWriter, nodes: &[Node]) -> Vec<u8> {
    let mut w = IwaWriter::new();
    let mut add = |id: u64, type_id: u32, payload: &ProtoWriter| {
        w.object(&ArchiveSpec {
            identifier: id,
            messages: vec![(type_id, payload.finish())],
            references: vec![],
        });
    };
    add(1, 1, ProtoWriter::new().message(2, &reference(2)));
    add(2, 2, ProtoWriter::new().message(3, tree));
    for (id, slide, children, level) in nodes {
        let mut node = ProtoWriter::new();
        for child in *children {
            node.message(1, &reference(*child));
        }
        if let Some(slide) = slide {
            node.message(2, &reference(*slide));
            add(*slide, 5, &ProtoWriter::new());
        }
        if let Some(level) = level {
            node.varint(21, *level);
        }
        add(*id, 4, &node);
    }
    zip_package(&[("Index/Document.iwa", &w.finish())], false)
}

#[test]
fn newer_files_store_the_level_on_the_slide_node() {
    let mut tree = ProtoWriter::new();
    for node in [10, 11, 12, 13] {
        tree.message(2, &reference(node));
    }
    let nodes: [Node; 4] = [
        (10, Some(50), &[], Some(1)),
        (11, Some(51), &[], Some(2)),
        (12, Some(52), &[], Some(3)),
        (13, Some(53), &[], None),
    ];
    assert_eq!(depths(iwa(&tree, &nodes)), vec![0, 1, 2, 0]);
}

#[test]
fn keynote_6_nests_the_nodes() {
    let mut tree = ProtoWriter::new();
    tree.message(1, &reference(9));
    let nodes: [Node; 5] = [
        (9, None, &[10, 13], None),
        (10, Some(50), &[11], None),
        (11, Some(51), &[12], None),
        (12, Some(52), &[], None),
        (13, Some(53), &[], None),
    ];
    assert_eq!(depths(iwa(&tree, &nodes)), vec![0, 1, 2, 0]);
}

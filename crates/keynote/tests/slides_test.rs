use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};
use keynote::{open_bytes, SlideRef};

fn refs(deck: &keynote::Presentation) -> Vec<SlideRef> {
    deck.slides().iter().map(|s| s.reference).collect()
}

fn reference(id: u64) -> ProtoWriter {
    let mut r = ProtoWriter::new();
    r.varint(1, id);
    r
}

fn object(writer: &mut IwaWriter, id: u64, type_id: u32, payload: &ProtoWriter) {
    writer.object(&ArchiveSpec {
        identifier: id,
        messages: vec![(type_id, payload.finish())],
        references: vec![],
    });
}

/// Document 1 -> show 2 -> slide tree; `tree` builds field 3 of the show.
fn iwa_deck(tree: &ProtoWriter, nodes: &[(u64, Option<u64>, &[u64])]) -> Vec<u8> {
    let mut writer = IwaWriter::new();
    object(&mut writer, 1, 1, ProtoWriter::new().message(2, &reference(2)));
    object(&mut writer, 2, 2, ProtoWriter::new().message(3, tree));
    for (node, slide, children) in nodes {
        let mut payload = ProtoWriter::new();
        for child in *children {
            payload.message(1, &reference(*child));
        }
        if let Some(slide) = slide {
            payload.message(2, &reference(*slide));
        }
        object(&mut writer, *node, 4, &payload);
    }
    for slide in [50, 51, 52] {
        object(&mut writer, slide, 5, &ProtoWriter::new());
    }
    zip_package(&[("Index/Document.iwa", &writer.finish())], false)
}

fn slide_objects(bytes: Vec<u8>) -> Vec<u64> {
    let deck = open_bytes(bytes).unwrap();
    refs(&deck)
        .into_iter()
        .map(|s| match s {
            SlideRef::Object(id) => id,
            SlideRef::XmlElement(_) => panic!("IWA deck"),
        })
        .collect()
}

#[test]
fn reads_the_flat_slide_list_of_newer_files() {
    let mut tree = ProtoWriter::new();
    tree.message(2, &reference(10))
        .message(2, &reference(11))
        .message(2, &reference(12));
    let deck = iwa_deck(
        &tree,
        &[(10, Some(52), &[]), (11, Some(50), &[]), (12, Some(51), &[])],
    );
    assert_eq!(slide_objects(deck), vec![52, 50, 51]);
}

#[test]
fn walks_the_nested_slide_tree_of_keynote_6_depth_first() {
    let mut tree = ProtoWriter::new();
    tree.message(1, &reference(9));
    let nodes: [(u64, Option<u64>, &[u64]); 4] = [
        (9, None, &[10, 12]),
        (10, Some(50), &[11]),
        (11, Some(51), &[]),
        (12, Some(52), &[]),
    ];
    assert_eq!(slide_objects(iwa_deck(&tree, &nodes)), vec![50, 51, 52]);
}

#[test]
fn skips_nodes_that_are_not_slide_nodes_and_survives_cycles() {
    let mut tree = ProtoWriter::new();
    tree.message(1, &reference(9));
    let nodes: [(u64, Option<u64>, &[u64]); 2] = [(9, None, &[10, 9]), (10, Some(50), &[9, 404])];
    assert_eq!(slide_objects(iwa_deck(&tree, &nodes)), vec![50]);
}

#[test]
fn lists_keynote_1_slides_in_the_slide_list_only() {
    let xml = br#"<presentation><master-slides><master-slide/></master-slides>
        <slide-list><slide id="a"/><slide id="b"><drawables/></slide></slide-list></presentation>"#;
    let deck = open_bytes(zip_package(&[("presentation.apxl", xml)], false)).unwrap();
    assert_eq!(
        refs(&deck),
        vec![SlideRef::XmlElement(0), SlideRef::XmlElement(1)]
    );
}

#[test]
fn lists_keynote_2_to_5_slides_with_namespaces() {
    let xml =
        br#"<key:presentation xmlns:key="urn:k"><key:master-slides><key:master-slide/></key:master-slides>
        <key:slide-list><key:slide key:depth="0"/><key:slide key:depth="1"/><key:slide/></key:slide-list>
        </key:presentation>"#;
    let deck = open_bytes(zip_package(&[("index.apxl", xml)], false)).unwrap();
    assert_eq!(deck.slides().len(), 3);
}

#[test]
fn malformed_xml_is_an_error() {
    let xml = b"<key:presentation><key:slide-list><key:slide></key:presentation>";
    assert!(open_bytes(zip_package(&[("index.apxl", xml)], false)).is_err());
}

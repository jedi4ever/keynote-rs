use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};
use keynote::open_bytes;

fn reference(id: u64) -> ProtoWriter {
    let mut r = ProtoWriter::new();
    r.varint(1, id);
    r
}

fn names(deck: &keynote::Presentation) -> Vec<Option<&str>> {
    deck.masters().iter().map(|m| m.name.as_deref()).collect()
}

fn slide_masters(deck: &keynote::Presentation) -> Vec<Option<usize>> {
    deck.slides().iter().map(|s| s.master).collect()
}

#[test]
fn keynote_1_slides_name_their_master_by_id() {
    let xml = br#"<presentation><master-slides><master-slide id="m1" name="Title &amp; Subtitle"/>
      <master-slide id="m2" name="Blank"/></master-slides><slide-list>
      <slide master-slide-id="m2"/><slide master-slide-id="m1"/><slide master-slide-id="gone"/></slide-list></presentation>"#;
    let deck = open_bytes(zip_package(&[("presentation.apxl", xml)], false)).unwrap();
    assert_eq!(names(&deck), vec![Some("Title & Subtitle"), Some("Blank")]);
    assert_eq!(slide_masters(&deck), vec![Some(1), Some(0), None]);
}

#[test]
fn keynote_2_to_5_slides_reference_masters_of_every_theme() {
    let xml = br#"<key:presentation xmlns:key="k" xmlns:sfa="a"><key:theme-list>
      <key:theme><key:master-slides><key:master-slide sfa:ID="A" key:name="Bullets"/></key:master-slides></key:theme>
      <key:theme><key:master-slides><key:master-slide sfa:ID="B" key:name="Photo"/></key:master-slides></key:theme>
      </key:theme-list><key:slide-list><key:slide><key:master-ref sfa:IDREF="B"/></key:slide></key:slide-list>
      </key:presentation>"#;
    let deck = open_bytes(zip_package(&[("index.apxl", xml)], false)).unwrap();
    assert_eq!(names(&deck), vec![Some("Bullets"), Some("Photo")]);
    assert_eq!(slide_masters(&deck), vec![Some(1)]);
    assert!(deck.slides()[0].text.is_empty(), "master text is not slide text");
}

#[test]
fn iwa_masters_come_from_the_theme_and_slide_field_17() {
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
    add(10, 5, ProtoWriter::new().message(17, &reference(41)));
    add(
        30,
        10,
        ProtoWriter::new()
            .message(2, &reference(31))
            .message(2, &reference(32)),
    );
    add(31, 4, ProtoWriter::new().message(2, &reference(40)));
    add(32, 4, ProtoWriter::new().message(2, &reference(41)));
    add(40, 5, ProtoWriter::new().string(10, "Title"));
    add(41, 5, ProtoWriter::new().string(10, "Blank"));
    let deck = open_bytes(zip_package(&[("Index/Document.iwa", &w.finish())], false)).unwrap();
    assert_eq!(names(&deck), vec![Some("Title"), Some("Blank")]);
    assert_eq!(slide_masters(&deck), vec![Some(1)]);
    assert_eq!(deck.slides().len(), 1, "masters are not slides");
}

#[test]
fn iwa_master_photo_placeholders_are_not_drawn_on_slides() {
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
    // Master drawables (field 7): a stock photo placeholder (picture field 7 = 3) and a
    // decoration picture (field 7 = 1).
    add(
        40,
        5,
        ProtoWriter::new()
            .message(7, &reference(50))
            .message(7, &reference(51)),
    );
    let mut placeholder = ProtoWriter::new();
    placeholder.varint(7, 3);
    add(50, 3005, &placeholder);
    let mut decoration = ProtoWriter::new();
    decoration.varint(7, 1);
    add(51, 3005, &decoration);
    let deck = open_bytes(zip_package(&[("Index/Document.iwa", &w.finish())], false)).unwrap();
    assert_eq!(deck.masters()[0].media.len(), 1, "only the decoration is drawn");
}

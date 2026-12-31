use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};
use keynote::{open_bytes, Comment};

fn reference(id: u64) -> ProtoWriter {
    let mut r = ProtoWriter::new();
    r.varint(1, id);
    r
}

#[test]
fn iwa_comments_carry_their_text_and_author() {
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
    add(10, 5, ProtoWriter::new().message(7, &reference(20)));
    let mut shape = ProtoWriter::new();
    shape.message(2, &reference(21));
    add(
        20,
        2014,
        ProtoWriter::new().message(1, &shape).message(2, &reference(22)),
    );
    add(21, 2001, ProtoWriter::new().string(3, "Check this\nsecond line"));
    add(22, 3056, ProtoWriter::new().message(3, &reference(23)));
    add(23, 212, ProtoWriter::new().string(1, "Ada"));
    let deck = open_bytes(zip_package(&[("Index/Document.iwa", &w.finish())], false)).unwrap();
    let slide = &deck.slides()[0];
    let expected = Comment {
        author: Some("Ada".into()),
        paragraphs: vec!["Check this".into(), "second line".into()],
        ..Comment::default()
    };
    assert_eq!(slide.comments, vec![expected]);
    assert!(slide.text.is_empty(), "comment text is not slide text");
}

#[test]
fn xml_comments_are_sticky_note_drawables_of_both_generations() {
    let storage = |text: &str| {
        format!("<sf:text><sf:text-storage><sf:text-body><sf:p>{text}</sf:p></sf:text-body></sf:text-storage></sf:text>")
    };
    let xml = format!(
        r#"<key:presentation xmlns:key="k" xmlns:sf="s"><key:slide-list><key:slide>
        <key:page><sf:layers><sf:layer><sf:drawables><sf:SFDStickyNoteInfo>{}</sf:SFDStickyNoteInfo>
        <sf:sticky-note>{}</sf:sticky-note><sf:sticky-note>{}</sf:sticky-note>
        </sf:drawables></sf:layer></sf:layers></key:page>
        <key:sticky-notes><sf:sticky-note>{}</sf:sticky-note></key:sticky-notes>
        </key:slide></key:slide-list></key:presentation>"#,
        storage("Keynote 3"),
        storage("Keynote 4"),
        storage(""),
        storage("slide-level list")
    );
    let deck = open_bytes(zip_package(&[("index.apxl", xml.as_bytes())], false)).unwrap();
    let comments = &deck.slides()[0].comments;
    let texts: Vec<_> = comments.iter().map(|c| c.paragraphs.clone()).collect();
    assert_eq!(
        texts,
        vec![
            vec!["Keynote 3".to_owned()],
            vec!["Keynote 4".to_owned()],
            vec![],
            vec!["slide-level list".to_owned()]
        ]
    );
    assert!(comments.iter().all(|c| c.author.is_none()));
}

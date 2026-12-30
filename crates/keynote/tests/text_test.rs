use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};
use keynote::{open_bytes, Slide};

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

fn storage(writer: &mut IwaWriter, id: u64, text: &str) {
    object(writer, id, 2001, ProtoWriter::new().string(3, text));
}

fn paragraphs(slide: &Slide) -> Vec<&str> {
    slide
        .text
        .iter()
        .flat_map(|block| block.paragraphs.iter().map(String::as_str))
        .collect()
}

/// A Keynote 6+ deck with one slide: a title placeholder, a group holding a text shape,
/// a comment, an image-like drawable without text, a hidden placeholder and a note.
fn iwa_deck() -> Vec<u8> {
    let mut w = IwaWriter::new();
    object(&mut w, 1, 1, ProtoWriter::new().message(2, &reference(2)));
    let mut tree = ProtoWriter::new();
    tree.message(2, &reference(3));
    object(&mut w, 2, 2, ProtoWriter::new().message(3, &tree));
    object(&mut w, 3, 4, ProtoWriter::new().message(2, &reference(10)));
    let mut slide = ProtoWriter::new();
    slide.message(5, &reference(20)).message(20, &reference(26)); // title, hidden number
    for drawable in [20, 21, 23, 24] {
        slide.message(7, &reference(drawable));
    }
    slide.message(27, &reference(25));
    object(&mut w, 10, 5, &slide);
    let mut shape_info = ProtoWriter::new();
    shape_info.message(2, &reference(30));
    object(
        &mut w,
        20,
        7,
        ProtoWriter::new().message(1, &shape_info).varint(2, 2),
    );
    object(&mut w, 21, 3008, ProtoWriter::new().message(2, &reference(22)));
    object(&mut w, 22, 2011, ProtoWriter::new().message(2, &reference(31)));
    object(&mut w, 23, 2014, ProtoWriter::new().message(2, &reference(32)));
    object(&mut w, 24, 3005, &ProtoWriter::new());
    object(&mut w, 25, 15, ProtoWriter::new().message(1, &reference(33)));
    let mut hidden = ProtoWriter::new();
    hidden.message(2, &reference(34));
    object(&mut w, 26, 7, ProtoWriter::new().message(1, &hidden));
    storage(&mut w, 30, "Quarterly review");
    storage(&mut w, 31, "first\tpoint\nsecond\u{2028}line\u{fffc}");
    storage(&mut w, 32, "a comment");
    storage(&mut w, 33, "Say hello");
    storage(&mut w, 34, "\u{fffc}");
    zip_package(&[("Index/Document.iwa", &w.finish())], false)
}

#[test]
fn iwa_slide_text_follows_the_visible_drawables() {
    let deck = open_bytes(iwa_deck()).unwrap();
    let slide = &deck.slides()[0];
    assert_eq!(
        paragraphs(slide),
        vec!["Quarterly review", "first\tpoint", "second\u{2028}line"]
    );
    assert_eq!(slide.text.len(), 2, "one block per text-bearing drawable");
    assert_eq!(slide.notes, vec!["Say hello"]);
}

#[test]
fn keynote_4_text_comes_from_referenced_placeholders_and_shapes() {
    let xml = br#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a"><key:slide-list>
      <key:slide sfa:ID="S1">
        <key:title-placeholder sfa:ID="T1"><key:text><sf:text-storage><sf:text-body>
          <sf:p>Fish &amp; chips</sf:p></sf:text-body></sf:text-storage></key:text></key:title-placeholder>
        <key:body-placeholder sfa:ID="B1"><key:text><sf:text-storage><sf:text-body>
          <sf:p>hidden body</sf:p></sf:text-body></sf:text-storage></key:text></key:body-placeholder>
        <key:page><sf:layers><sf:layer><sf:drawables>
          <sf:title-placeholder-ref sfa:IDREF="T1"/>
          <sf:shape><sf:text><sf:text-storage><sf:text-body><sf:p>one<sf:tab/>two<sf:lnbr/>three<sf:br/></sf:p><sf:p>a<sf:br/>b</sf:p>
            <sf:p><sf:span>four</sf:span></sf:p></sf:text-body></sf:text-storage></sf:text></sf:shape>
        </sf:drawables></sf:layer></sf:layers></key:page>
        <key:sticky-notes><key:sticky-note><sf:text-storage><sf:text-body><sf:p>comment</sf:p>
          </sf:text-body></sf:text-storage></key:sticky-note></key:sticky-notes>
        <key:notes><sf:text-storage><sf:text-body><sf:p>Speaker note</sf:p></sf:text-body></sf:text-storage></key:notes>
      </key:slide></key:slide-list></key:presentation>"#;
    let deck = open_bytes(zip_package(&[("index.apxl", xml)], false)).unwrap();
    let slide = &deck.slides()[0];
    assert_eq!(
        paragraphs(slide),
        vec!["Fish & chips", "one\ttwo\u{2028}three", "a", "b", "four"]
    );
    assert_eq!(slide.notes, vec!["Speaker note"]);
}

#[test]
fn keynote_2_text_comes_from_the_headline_bullets() {
    let xml = br#"<key:presentation xmlns:key="k" xmlns:sf="s"><key:slide-list><key:slide>
      <key:bullets><key:headline key:depth="0"><key:text><sf:text-storage><sf:text-body><sf:layout>
        <sf:p>Title</sf:p></sf:layout></sf:text-body></sf:text-storage></key:text></key:headline>
      <key:headline key:depth="1"><key:text><sf:text-storage><sf:text-body><sf:layout>
        <sf:p>bullet 1</sf:p></sf:layout></sf:text-body></sf:text-storage></key:text></key:headline>
      </key:bullets></key:slide></key:slide-list></key:presentation>"#;
    let deck = open_bytes(zip_package(&[("index.apxl", xml)], false)).unwrap();
    assert_eq!(paragraphs(&deck.slides()[0]), vec!["Title", "bullet 1"]);
}

#[test]
fn keynote_1_text_comes_from_bullets_and_text_boxes_not_plugins() {
    let xml = br#"<presentation><slide-list><slide>
      <drawables><title/><textbox><content>Free text</content></textbox>
        <plugin><plugin-data><content>3</content></plugin-data></plugin></drawables>
      <bullets><bullet level="0"><content>Titre</content></bullet>
        <bullet level="1"><content>text</content></bullet></bullets>
      <notes><content>a note</content></notes>
      </slide></slide-list></presentation>"#;
    let deck = open_bytes(zip_package(&[("presentation.apxl", xml)], false)).unwrap();
    let slide = &deck.slides()[0];
    assert_eq!(paragraphs(slide), vec!["Free text", "Titre", "text"]);
    assert_eq!(slide.notes, vec!["a note"]);
}

//! The convenience accessors of the model: titles, plain text, counts, tables as TSV.

use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};
use keynote::{open, open_bytes, MediaKind};

fn apxl(xml: &[u8]) -> keynote::Presentation {
    open_bytes(zip_package(&[("index.apxl", xml)], false)).unwrap()
}

const KEYNOTE_2: &[u8] = br#"<key:presentation xmlns:key="k" xmlns:sf="s"><key:slide-list><key:slide>
  <key:bullets><key:headline key:depth="0"><key:text><sf:text-storage><sf:text-body><sf:layout>
    <sf:p>Quarterly<sf:lnbr/>review</sf:p></sf:layout></sf:text-body></sf:text-storage></key:text></key:headline>
  <key:headline key:depth="1"><key:text><sf:text-storage><sf:text-body><sf:layout>
    <sf:p>bullet 1</sf:p><sf:p>bullet 2</sf:p></sf:layout></sf:text-body></sf:text-storage></key:text></key:headline>
  </key:bullets><key:notes><sf:text-storage><sf:text-body><sf:p>Say hi</sf:p><sf:p>Smile</sf:p>
  </sf:text-body></sf:text-storage></key:notes></key:slide>
  <key:slide><key:bullets><key:headline key:depth="1"><key:text><sf:text-storage><sf:text-body>
    <sf:layout><sf:p>no title here</sf:p></sf:layout></sf:text-body></sf:text-storage></key:text>
  </key:headline></key:bullets></key:slide></key:slide-list></key:presentation>"#;

#[test]
fn keynote_2_title_is_the_depth_0_headline() {
    let deck = apxl(KEYNOTE_2);
    assert_eq!(deck.slide_count(), 2);
    let slide = &deck.slides()[0];
    assert_eq!(slide.title().as_deref(), Some("Quarterly review"));
    assert_eq!(slide.plain_text(), "Quarterly\nreview\n\nbullet 1\nbullet 2");
    assert_eq!(slide.notes_text(), "Say hi\nSmile");
    assert_eq!(deck.slides()[1].title(), None, "a body without a title");
    assert_eq!(deck.slides()[1].notes_text(), "");
}

#[test]
fn keynote_4_title_is_the_title_placeholder() {
    let deck = apxl(
        br#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a"><key:slide-list>
      <key:slide><key:title-placeholder sfa:ID="T1"><key:text><sf:text-storage><sf:text-body>
        <sf:p>Fish &amp; chips</sf:p></sf:text-body></sf:text-storage></key:text></key:title-placeholder>
        <key:page><sf:layers><sf:layer><sf:drawables>
          <sf:shape><sf:text><sf:text-storage><sf:text-body><sf:p>a box</sf:p></sf:text-body>
          </sf:text-storage></sf:text></sf:shape><sf:title-placeholder-ref sfa:IDREF="T1"/>
        </sf:drawables></sf:layer></sf:layers></key:page></key:slide></key:slide-list></key:presentation>"#,
    );
    let slide = &deck.slides()[0];
    assert_eq!(slide.title().as_deref(), Some("Fish & chips"));
    assert!(!slide.text[0].title, "the text box is not the title");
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

/// One Keynote 6+ slide: a text box (21), then the placeholder (20) slide field 5 names.
fn iwa_deck(title_field: bool) -> Vec<u8> {
    let mut w = IwaWriter::new();
    object(&mut w, 1, 1, ProtoWriter::new().message(2, &reference(2)));
    let mut tree = ProtoWriter::new();
    tree.message(2, &reference(3));
    object(&mut w, 2, 2, ProtoWriter::new().message(3, &tree));
    object(&mut w, 3, 4, ProtoWriter::new().message(2, &reference(10)));
    let mut slide = ProtoWriter::new();
    if title_field {
        slide.message(5, &reference(20));
    }
    slide.message(7, &reference(21)).message(7, &reference(20));
    object(&mut w, 10, 5, &slide);
    let mut shape = ProtoWriter::new();
    shape.message(2, &reference(30));
    object(&mut w, 20, 7, ProtoWriter::new().message(1, &shape));
    object(&mut w, 21, 2011, ProtoWriter::new().message(2, &reference(31)));
    object(&mut w, 30, 2001, ProtoWriter::new().string(3, "Results"));
    object(&mut w, 31, 2001, ProtoWriter::new().string(3, "up 10%"));
    zip_package(&[("Index/Document.iwa", &w.finish())], false)
}

#[test]
fn keynote_6_title_is_the_placeholder_of_slide_field_5() {
    let deck = open_bytes(iwa_deck(true)).unwrap();
    assert_eq!(deck.slides()[0].title().as_deref(), Some("Results"));
    assert_eq!(deck.slides()[0].plain_text(), "up 10%\n\nResults");
    let deck = open_bytes(iwa_deck(false)).unwrap();
    assert_eq!(deck.slides()[0].title(), None, "no field 5, no title");
}

#[test]
fn name_is_the_file_stem_when_opened_from_a_path() {
    let path = std::env::temp_dir().join(format!("kn-name-{}.key", std::process::id()));
    std::fs::write(&path, zip_package(&[("index.apxl", KEYNOTE_2)], false)).unwrap();
    let deck = open(&path).unwrap();
    assert_eq!(
        deck.name(),
        Some(format!("kn-name-{}", std::process::id()).as_str())
    );
    assert_eq!(apxl(KEYNOTE_2).name(), None, "bytes have no name");
    std::fs::remove_file(path).unwrap();
}

#[test]
fn tables_and_media_are_listed_with_their_slide() {
    let deck = apxl(
        br#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a"><key:slide-list>
      <key:slide/><key:slide><key:page><sf:layers><sf:layer><sf:drawables>
        <sf:tabular-info><sf:tabular-model><sf:grid sf:numrows="2" sf:numcols="2"><sf:datasource>
          <sf:t sf:ct="0"><sf:ct sfa:s="a&#9;b"/></sf:t><sf:n sf:v="2"/><sf:g sf:ct="255"/><sf:b sf:v="1"/>
        </sf:datasource></sf:grid></sf:tabular-model></sf:tabular-info>
        <sf:media><sf:content><sf:image-media><sf:filtered-image><sf:filtered>
          <sf:data sf:path="Data/pic 1.png"/></sf:filtered></sf:filtered-image></sf:image-media>
        </sf:content></sf:media>
      </sf:drawables></sf:layer></sf:layers></key:page></key:slide></key:slide-list></key:presentation>"#,
    );
    let tables: Vec<_> = deck.tables().collect();
    assert_eq!(tables.len(), 1);
    assert_eq!(tables[0].0, 1, "on the second slide");
    assert_eq!(tables[0].1.to_tsv(), "a b\t2\n\tTRUE\n");
    assert_eq!(tables[0].1.row(1).map(<[_]>::len), Some(2));
    assert!(tables[0].1.row(2).is_none());
    let media: Vec<_> = deck.media().collect();
    assert_eq!(media.len(), 1, "{media:?}");
    assert_eq!((media[0].0, media[0].1.kind), (1, MediaKind::Image));
    assert_eq!(media[0].1.file_name(), Some("pic 1.png"));
}

#[test]
fn master_of_finds_the_slides_master() {
    let xml = br#"<presentation><master-slides><master-slide id="m1" name="Title &amp; Bullets"/>
      </master-slides><slide-list><slide master-slide-id="m1"/><slide/></slide-list></presentation>"#;
    let deck = open_bytes(zip_package(&[("presentation.apxl", xml)], false)).unwrap();
    let master = deck.master_of(&deck.slides()[0]).and_then(|m| m.name.as_deref());
    assert_eq!(master, Some("Title & Bullets"));
    assert!(deck.master_of(&deck.slides()[1]).is_none());
}

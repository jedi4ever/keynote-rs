use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};
use keynote::{open_bytes, ListLabel};

fn reference(id: u64) -> ProtoWriter {
    let mut r = ProtoWriter::new();
    r.varint(1, id);
    r
}

/// An attribute-table entry `{1: index, 2: value}` (a reference or a plain level).
fn entry(index: u64, value: Result<u64, u64>) -> ProtoWriter {
    let mut e = ProtoWriter::new();
    e.varint(1, index);
    match value {
        Ok(id) => e.message(2, &reference(id)),
        Err(level) => e.varint(2, level),
    };
    e
}

fn labels(deck: &keynote::Presentation) -> Vec<(u32, Option<ListLabel>)> {
    let paragraphs = deck.slides()[0].text.iter().flat_map(|b| b.styled.iter());
    paragraphs.map(|p| (p.level, p.label.clone())).collect()
}

#[test]
fn iwa_paragraphs_take_levels_and_labels_from_the_storage_and_list_style() {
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
    add(10, 5, ProtoWriter::new().message(7, &reference(20)));
    add(20, 2011, ProtoWriter::new().message(2, &reference(30)));
    // Levels 0, 1, 1, 0: "a" bullet, "b" and "c" numbered (i), (ii), "d" bullet.
    let mut levels = ProtoWriter::new();
    levels
        .message(1, &entry(0, Err(0)))
        .message(1, &entry(2, Err(1)))
        .message(1, &entry(6, Err(0)));
    let mut lists = ProtoWriter::new();
    lists.message(1, &entry(0, Ok(40)));
    let mut storage = ProtoWriter::new();
    storage
        .string(3, "a\nb\nc\nd")
        .message(6, &levels)
        .message(7, &lists);
    add(30, 2001, &storage);
    // List style: level 0 a bullet `•`, level 1 numbers with code 7 = lower roman in ().
    let mut style = ProtoWriter::new();
    style
        .varint(11, 2)
        .varint(11, 3)
        .varint(15, 0)
        .varint(15, 7)
        .string(16, "•")
        .string(16, "-");
    style.fixed32(13, 25f32.to_bits()).fixed32(13, 60f32.to_bits());
    add(40, 2023, &style);
    let deck = open_bytes(zip_package(&[("Index/Document.iwa", &w.finish())], false)).unwrap();
    let bullet = || Some(ListLabel::Bullet("•".into()));
    let number = |n: &str| Some(ListLabel::Number(n.into()));
    assert_eq!(
        labels(&deck),
        vec![
            (0, bullet()),
            (1, number("(i)")),
            (1, number("(ii)")),
            (0, bullet())
        ]
    );
    let second = &deck.slides()[0].text[0].styled[1];
    assert_eq!(second.label_indent, Some(60.0));
}

/// The label arrays hold the title level first: `sf:list-level` N reads item N (Keynote
/// draws a bullet on level 1 of dir 5 `bullets.key`, whose item 0 is `none`).
#[test]
fn keynote_4_5_paragraphs_take_labels_from_the_list_style_of_their_paragraph_style() {
    let xml = br#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a" key:version="92008102400">
      <sf:stylesheet sfa:ID="S">
        <sf:liststyle sfa:ID="L1"><sf:property-map>
          <sf:listLabelTypes><sf:array>
            <sf:list-label-typeinfo sf:type="none"/>
            <sf:list-label-typeinfo sf:type="text"><sf:text-label sf:type="bullet" sf:format="&#x2756;"/></sf:list-label-typeinfo>
          </sf:array></sf:listLabelTypes>
          <sf:listLabelIndents><sf:array><sf:number sfa:number="0"/><sf:number sfa:number="25"/></sf:array></sf:listLabelIndents>
        </sf:property-map></sf:liststyle>
        <sf:paragraphstyle sfa:ID="P1"><sf:property-map>
          <sf:listStyle><sf:liststyle-ref sfa:IDREF="L1"/></sf:listStyle>
          <sf:spaceBefore><sf:number sfa:number="12"/></sf:spaceBefore>
        </sf:property-map></sf:paragraphstyle>
      </sf:stylesheet>
      <key:slide-list><key:slide><key:page><sf:layers><sf:layer><sf:drawables>
      <sf:shape><sf:text><sf:text-storage><sf:text-body>
        <sf:p sf:style="P1">title</sf:p><sf:p sf:style="P1" sf:list-level="1">point</sf:p>
      </sf:text-body></sf:text-storage></sf:text></sf:shape>
      </sf:drawables></sf:layer></sf:layers></key:page></key:slide></key:slide-list></key:presentation>"#;
    let deck = open_bytes(zip_package(&[("index.apxl", xml)], false)).unwrap();
    assert_eq!(
        labels(&deck),
        vec![(0, None), (0, Some(ListLabel::Bullet("❖".into())))]
    );
    let point = &deck.slides()[0].text[0].styled[1];
    assert_eq!((point.label_indent, point.space_before), (Some(25.0), Some(12.0)));
}

use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};
use keynote::{open_bytes, Alignment, CharStyle, Paragraph, Presentation};

fn styled(deck: &Presentation) -> Vec<Paragraph> {
    deck.slides()[0]
        .text
        .iter()
        .flat_map(|b| b.styled.clone())
        .collect()
}

#[test]
fn keynote_2_5_styles_inherit_through_stylesheets_and_empty_properties_reset() {
    // The slide stylesheet's paragraph style refines the same-named master style, which is
    // bold Geneva 24 in red and centred; the span style unsets bold with an empty element.
    let xml = br#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a">
      <key:stylesheet sfa:ID="M"><sf:styles>
        <sf:paragraphstyle sfa:ID="P0" sf:ident="body"><sf:property-map>
          <sf:fontName><sf:string sfa:string="Geneva"/></sf:fontName>
          <sf:fontSize><sf:number sfa:number="24" sfa:type="f"/></sf:fontSize>
          <sf:bold><sf:number sfa:number="1" sfa:type="c"/></sf:bold>
          <sf:fontColor><sf:color sfa:r="1" sfa:g="0" sfa:b="0" sfa:a="1"/></sf:fontColor>
          <sf:alignment><sf:number sfa:number="2" sfa:type="i"/></sf:alignment>
        </sf:property-map></sf:paragraphstyle></sf:styles></key:stylesheet>
      <key:slide-list><key:slide>
      <key:stylesheet sfa:ID="S"><sf:styles>
        <sf:paragraphstyle sfa:ID="P1" sf:ident="body" sf:parent-ident="body"><sf:property-map/></sf:paragraphstyle>
      </sf:styles><sf:anon-styles>
        <sf:characterstyle sfa:ID="C1"><sf:property-map><sf:bold/></sf:property-map></sf:characterstyle>
      </sf:anon-styles><sf:parent-ref sfa:IDREF="M"/></key:stylesheet>
      <key:page><sf:layers><sf:layer><sf:drawables><sf:shape><sf:text><sf:text-storage>
        <sf:stylesheet-ref sfa:IDREF="S"/><sf:text-body><sf:p sf:style="P1">bold <sf:span sf:style="C1">plain</sf:span>
        <sf:link href="https://example.org">link</sf:link></sf:p></sf:text-body>
      </sf:text-storage></sf:text></sf:shape></sf:drawables></sf:layer></sf:layers></key:page>
      </key:slide></key:slide-list></key:presentation>"#;
    let deck = open_bytes(zip_package(&[("index.apxl", xml)], false)).unwrap();
    let paragraphs = styled(&deck);
    assert_eq!(paragraphs.len(), 1);
    let p = &paragraphs[0];
    assert_eq!(p.alignment, Some(Alignment::Center));
    let runs: Vec<_> = p
        .runs
        .iter()
        .map(|r| (r.text.trim(), r.style.bold, r.link.as_deref()))
        .collect();
    assert_eq!(
        runs,
        vec![
            ("bold", Some(true), None),
            ("plain", None, None),
            ("", Some(true), None),
            ("link", Some(true), Some("https://example.org"))
        ]
    );
    let red = p.runs[0].style.color.unwrap();
    assert_eq!(
        (
            red.red,
            red.green,
            p.runs[0].style.size,
            p.runs[0].style.font.as_deref()
        ),
        (1.0, 0.0, Some(24.0), Some("Geneva"))
    );
}

fn reference(id: u64) -> ProtoWriter {
    let mut r = ProtoWriter::new();
    r.varint(1, id);
    r
}

/// An attribute table `{1: {1: index, 2: {1: object}}}*`; object 0 = none.
fn attribute_table(entries: &[(u64, u64)]) -> ProtoWriter {
    let mut table = ProtoWriter::new();
    for (index, object) in entries {
        let mut entry = ProtoWriter::new();
        entry.varint(1, *index);
        if *object != 0 {
            entry.message(2, &reference(*object));
        }
        table.message(1, &entry);
    }
    table
}

#[test]
fn iwa_runs_follow_character_style_and_hyperlink_tables() {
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
    add(20, 2011, ProtoWriter::new().message(2, &reference(21)));
    // Paragraph style 30: Helvetica 20, centred; its parent 31: italic.
    let mut chars = ProtoWriter::new();
    chars.fixed32(3, 20f32.to_bits()).string(5, "Helvetica");
    let mut base = ProtoWriter::new();
    base.message(3, &reference(31));
    let mut para_props = ProtoWriter::new();
    para_props.varint(1, 2);
    add(
        30,
        2022,
        ProtoWriter::new()
            .message(1, &base)
            .message(11, &chars)
            .message(12, &para_props),
    );
    add(
        31,
        2022,
        ProtoWriter::new().message(11, ProtoWriter::new().varint(2, 1)),
    );
    // Character style 32: bold.
    add(
        32,
        2021,
        ProtoWriter::new().message(11, ProtoWriter::new().varint(1, 1)),
    );
    add(
        33,
        2032,
        ProtoWriter::new().string(1, "x").string(2, "https://example.org"),
    );
    let mut storage = ProtoWriter::new();
    storage
        .string(3, "ab cd\nef")
        .message(5, &attribute_table(&[(0, 30)]))
        .message(8, &attribute_table(&[(0, 0), (3, 32), (5, 0)]))
        .message(11, &attribute_table(&[(0, 0), (6, 33)]));
    add(21, 2001, &storage);
    let deck = open_bytes(zip_package(&[("Index/Document.iwa", &w.finish())], false)).unwrap();
    let paragraphs = styled(&deck);
    let base = CharStyle {
        font: Some("Helvetica".into()),
        size: Some(20.0),
        italic: Some(true),
        ..CharStyle::default()
    };
    let bold = CharStyle {
        bold: Some(true),
        ..base.clone()
    };
    let runs: Vec<Vec<_>> = paragraphs
        .iter()
        .map(|p| {
            p.runs
                .iter()
                .map(|r| (r.text.as_str(), r.style.clone(), r.link.as_deref()))
                .collect()
        })
        .collect();
    assert_eq!(
        runs,
        vec![
            vec![("ab ", base.clone(), None), ("cd", bold, None)],
            vec![("ef", base, Some("https://example.org"))],
        ]
    );
    assert_eq!(paragraphs[0].alignment, Some(Alignment::Center));
}

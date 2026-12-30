use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};
use keynote::{open_bytes, Frame, Presentation, Size};

#[test]
fn keynote_1_slide_size_comes_from_the_theme() {
    let xml = br#"<presentation><theme slide-size="800 600"/><slide-list/></presentation>"#;
    let deck = open_bytes(zip_package(&[("presentation.apxl", xml)], false)).unwrap();
    assert_eq!(
        deck.slide_size(),
        Some(Size {
            width: 800.0,
            height: 600.0
        })
    );
}

#[test]
fn keynote_2_to_5_slide_size_is_the_root_size() {
    let xml = br#"<key:presentation xmlns:key="k" xmlns:sfa="a"><key:size sfa:w="1920" sfa:h="1080"/>
      <key:master-slide><key:size sfa:w="1" sfa:h="1"/></key:master-slide><key:slide-list/></key:presentation>"#;
    let deck = open_bytes(zip_package(&[("index.apxl", xml)], false)).unwrap();
    assert_eq!(
        deck.slide_size(),
        Some(Size {
            width: 1920.0,
            height: 1080.0
        })
    );
}

#[test]
fn iwa_slide_size_is_show_field_4_and_bad_sizes_are_dropped() {
    let deck = |width: f32| {
        let mut w = IwaWriter::new();
        let mut document = ProtoWriter::new();
        let mut show_ref = ProtoWriter::new();
        show_ref.varint(1, 2);
        document.message(2, &show_ref);
        w.object(&ArchiveSpec {
            identifier: 1,
            messages: vec![(1, document.finish())],
            references: vec![],
        });
        let mut size = ProtoWriter::new();
        size.fixed32(1, width.to_bits()).fixed32(2, 768f32.to_bits());
        let mut show = ProtoWriter::new();
        show.message(4, &size);
        w.object(&ArchiveSpec {
            identifier: 2,
            messages: vec![(2, show.finish())],
            references: vec![],
        });
        open_bytes(zip_package(&[("Index/Document.iwa", &w.finish())], false)).unwrap()
    };
    assert_eq!(
        deck(1024.0).slide_size(),
        Some(Size {
            width: 1024.0,
            height: 768.0
        })
    );
    assert_eq!(deck(f32::NAN).slide_size(), None);
    assert_eq!(deck(-5.0).slide_size(), None);
}

fn frames(deck: &Presentation) -> Vec<Option<Frame>> {
    deck.slides()[0].text.iter().map(|b| b.frame).collect()
}

#[allow(clippy::unnecessary_wraps)] // compared with `Option<Frame>` fields
fn frame(x: f64, y: f64, width: f64, height: f64) -> Option<Frame> {
    Some(Frame { x, y, width, height })
}

#[test]
fn keynote_1_frames_come_from_attributes_and_the_master() {
    let xml = br#"<presentation><master-slide id="m"><drawables>
      <title size="644 203" location="78 101"/><body size="644 70" location="78 309"/></drawables></master-slide>
      <slide-list><slide master-slide-id="m"><drawables><title visibility="tracks-master"/>
      <body size="600 300" location="10 20"/>
      <textbox size="199.5 35" transformation="1 0 0 1 9.5 192.5"><content>box</content></textbox></drawables>
      <bullets><bullet level="0"><content>Title</content></bullet><bullet level="1"><content>one</content></bullet>
      <bullet level="2"><content>two</content></bullet></bullets></slide></slide-list></presentation>"#;
    let deck = open_bytes(zip_package(&[("presentation.apxl", xml)], false)).unwrap();
    let paragraphs: Vec<_> = deck.slides()[0]
        .text
        .iter()
        .map(|b| b.paragraphs.clone())
        .collect();
    assert_eq!(paragraphs, vec![vec!["box"], vec!["Title"], vec!["one", "two"]]);
    assert_eq!(
        frames(&deck),
        vec![
            frame(9.5, 192.5, 199.5, 35.0),
            frame(78.0, 101.0, 644.0, 203.0),
            frame(10.0, 20.0, 600.0, 300.0)
        ]
    );
}

#[test]
fn keynote_2_3_placeholder_frames_come_from_placeholder_styles() {
    // The slide's own placeholder geometry is a dummy; the master's placeholder style holds
    // the frame inside its property map (a `geometry` property wrapping a `geometry`).
    let xml = br#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a">
      <sf:placeholder-style sfa:ID="PS"><sf:property-map><sf:geometry><sf:geometry>
        <sf:size sfa:w="824" sfa:h="192"/><sf:position sfa:x="100" sfa:y="20"/></sf:geometry></sf:geometry>
      </sf:property-map></sf:placeholder-style>
      <key:master-slide sfa:ID="M"><key:title-placeholder><sf:style><sf:placeholder-style-ref sfa:IDREF="PS"/>
      </sf:style></key:title-placeholder></key:master-slide>
      <key:slide-list><key:slide><key:master-ref sfa:IDREF="M"/>
      <key:title-placeholder><sf:geometry><sf:size sfa:w="100" sfa:h="100"/><sf:position sfa:x="0" sfa:y="0"/></sf:geometry></key:title-placeholder>
      <key:bullets><key:headline key:depth="0"><key:text><sf:text-storage><sf:text-body><sf:p>Title</sf:p>
      </sf:text-body></sf:text-storage></key:text></key:headline></key:bullets></key:slide></key:slide-list></key:presentation>"#;
    let deck = open_bytes(zip_package(&[("index.apxl", xml)], false)).unwrap();
    assert_eq!(frames(&deck), vec![frame(100.0, 20.0, 824.0, 192.0)]);
}

#[test]
fn keynote_4_5_shapes_and_tables_carry_their_geometry() {
    let xml = br#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a"><key:slide-list><key:slide>
      <key:page><sf:layers><sf:layer><sf:drawables>
      <sf:shape><sf:geometry><sf:size sfa:w="227" sfa:h="100"/><sf:position sfa:x="142" sfa:y="152"/></sf:geometry>
        <sf:text><sf:text-storage><sf:text-body><sf:p>shape</sf:p></sf:text-body></sf:text-storage></sf:text></sf:shape>
      <sf:tabular-info><sf:geometry-ref sfa:IDREF="G"/><sf:tabular-model><sf:grid sf:numrows="1" sf:numcols="1">
        <sf:datasource/></sf:grid></sf:tabular-model></sf:tabular-info>
      </sf:drawables></sf:layer></sf:layers></key:page></key:slide></key:slide-list>
      <sf:geometry sfa:ID="G"><sf:size sfa:w="825" sfa:h="330"/><sf:position sfa:x="99" sfa:y="98"/></sf:geometry>
      </key:presentation>"#;
    let deck = open_bytes(zip_package(&[("index.apxl", xml)], false)).unwrap();
    assert_eq!(frames(&deck), vec![frame(142.0, 152.0, 227.0, 100.0)]);
    assert_eq!(deck.slides()[0].tables[0].frame, frame(99.0, 98.0, 825.0, 330.0));
}

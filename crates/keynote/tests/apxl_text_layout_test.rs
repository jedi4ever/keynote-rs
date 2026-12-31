//! Keynote 2-5 text box layout (ADR 0045): vertical alignment, insets, shrinking and columns
//! from the layout style a text frame names, its parents, and the drawable style's
//! `layoutStyle`.

use iwork_testkit::zip_package;
use keynote::{open_bytes, Columns, TextLayout, VerticalAlign};

fn number(name: &str, value: &str) -> String {
    format!(r#"<sf:{name}><sf:number sfa:number="{value}" sfa:type="i"/></sf:{name}>"#)
}

const STYLES: &str = r#"<key:stylesheet sfa:ID="S"><sf:styles>
  <sf:layoutstyle sfa:ID="L0" sf:ident="textboxLayoutStyleID"><sf:property-map>
    <sf:shrinkTextToFit><sf:number sfa:number="1" sfa:type="i"/></sf:shrinkTextToFit>
    <sf:padding><sf:padding sf:top="5" sf:left="3" sf:bottom="9" sf:right="7"/></sf:padding>
    <sf:columns><sf:columns sf:equal-columns="true"><sf:column sf:index="1" sf:width="0.475" sf:spacing="0.05"/><sf:column sf:index="2" sf:width="0.475"/></sf:columns></sf:columns>
    <sf:verticalAlignment><sf:number sfa:number="1" sfa:type="i"/></sf:verticalAlignment>
  </sf:property-map></sf:layoutstyle>
  <sf:layoutstyle sfa:ID="L2" sf:ident="plain"><sf:property-map>
    <sf:padding><sf:padding sf:top="4" sf:left="4" sf:bottom="4" sf:right="4"/></sf:padding>
    <sf:columns><sf:columns sf:equal-columns="false"><sf:column sf:index="1" sf:width="1"/></sf:columns></sf:columns>
  </sf:property-map></sf:layoutstyle>
  <sf:graphic-style sfa:ID="G"><sf:property-map><sf:layoutStyle><sf:layoutstyle-ref sfa:IDREF="L2"/></sf:layoutStyle></sf:property-map></sf:graphic-style>
</sf:styles><sf:anon-styles>
  <sf:layoutstyle sfa:ID="L1" sf:parent-ident="textboxLayoutStyleID"><sf:property-map>VALIGN</sf:property-map></sf:layoutstyle>
</sf:anon-styles></key:stylesheet>"#;

fn storage(text: &str) -> String {
    format!(
        r#"<sf:text-storage><sf:stylesheet-ref sfa:IDREF="S"/><sf:text-body><sf:p>{text}</sf:p></sf:text-body></sf:text-storage>"#
    )
}

fn layouts(own_alignment: &str) -> Vec<Option<TextLayout>> {
    let drawables = format!(
        r#"<sf:shape><sf:geometry><sf:size sfa:w="200" sfa:h="100"/><sf:position sfa:x="10" sfa:y="20"/></sf:geometry>
  <sf:text sf:layoutstyle="L1">{}</sf:text></sf:shape>
<sf:shape><sf:geometry><sf:size sfa:w="200" sfa:h="100"/><sf:position sfa:x="10" sfa:y="200"/></sf:geometry>
  <sf:style><sf:graphic-style-ref sfa:IDREF="G"/></sf:style><sf:text>{}</sf:text></sf:shape>
<sf:shape><sf:geometry><sf:size sfa:w="200" sfa:h="100"/><sf:position sfa:x="300" sfa:y="200"/></sf:geometry>
  <sf:text>{}</sf:text></sf:shape>"#,
        storage("own"),
        storage("styled"),
        storage("none")
    );
    let xml = format!(
        r#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a"><key:slide-list><key:slide>{}
  <key:page><sf:layers><sf:layer><sf:drawables>{drawables}</sf:drawables></sf:layer></sf:layers></key:page>
</key:slide></key:slide-list></key:presentation>"#,
        STYLES.replace("VALIGN", own_alignment)
    );
    let deck = open_bytes(zip_package(&[("index.apxl", xml.as_bytes())], false)).unwrap();
    deck.slides()[0].text.iter().map(|b| b.layout).collect()
}

#[test]
fn a_text_frame_takes_its_layout_style_and_the_parents_of_it() {
    let layouts = layouts(&number("verticalAlignment", "2"));
    let expected = TextLayout {
        vertical: VerticalAlign::Bottom,
        shrink_to_fit: true,
        insets: Some([3.0, 5.0, 7.0, 9.0]),
        columns: Some(Columns { count: 2, gap: 0.05 }),
    };
    assert_eq!(layouts[0], Some(expected));
    // From the drawable's graphic style: insets, one unequal column = no columns.
    let styled = TextLayout {
        insets: Some([4.0; 4]),
        ..TextLayout::default()
    };
    assert_eq!(layouts[1], Some(styled));
    // Nothing stored anywhere: no layout (the frame stays a minimum height).
    assert_eq!(layouts[2], None);
}

#[test]
fn an_inherited_vertical_alignment_counts_and_an_empty_one_stops_inheritance() {
    assert_eq!(layouts("")[0].map(|l| l.vertical), Some(VerticalAlign::Middle));
    let unset = layouts("<sf:verticalAlignment/>");
    assert_eq!(unset[0].map(|l| l.vertical), Some(VerticalAlign::Top));
}

#[test]
fn a_keynote_2_bullet_outline_takes_the_placeholder_styles_alignment() {
    // Keynote 2 placeholder styles hold `verticalAlignment` themselves; the slide's own
    // placeholder has no style, so the master's counts.
    let xml = br#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a">
      <sf:placeholder-style sfa:ID="PS"><sf:property-map>
        <sf:verticalAlignment><sf:number sfa:number="2" sfa:type="i"/></sf:verticalAlignment>
        <sf:layoutStyle><sf:null/></sf:layoutStyle></sf:property-map></sf:placeholder-style>
      <key:master-slide sfa:ID="M"><key:title-placeholder><sf:style><sf:placeholder-style-ref sfa:IDREF="PS"/>
      </sf:style></key:title-placeholder></key:master-slide>
      <key:slide-list><key:slide><key:master-ref sfa:IDREF="M"/>
      <key:bullets><key:headline key:depth="0"><key:text><sf:text-storage><sf:text-body><sf:p>Title</sf:p>
      </sf:text-body></sf:text-storage></key:text></key:headline></key:bullets></key:slide></key:slide-list></key:presentation>"#;
    let deck = open_bytes(zip_package(&[("index.apxl", xml)], false)).unwrap();
    let layout = deck.slides()[0].text[0].layout.unwrap();
    assert_eq!(layout.vertical, VerticalAlign::Bottom);
}

#[test]
fn a_keynote_2_text_body_names_its_layout_style_by_ident() {
    let body = r#"<sf:text-storage><sf:stylesheet-ref sfa:IDREF="S"/><sf:text-body><sf:layout sf:style="textboxLayoutStyleID"><sf:p>two</sf:p></sf:layout></sf:text-body></sf:text-storage>"#;
    let xml = format!(
        r#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a"><key:slide-list><key:slide>{}
  <key:page><sf:layers><sf:layer><sf:drawables><sf:shape><sf:geometry><sf:size sfa:w="200" sfa:h="100"/><sf:position sfa:x="0" sfa:y="0"/></sf:geometry>
  <sf:text>{body}</sf:text></sf:shape></sf:drawables></sf:layer></sf:layers></key:page>
</key:slide></key:slide-list></key:presentation>"#,
        STYLES.replace("VALIGN", "")
    );
    let deck = open_bytes(zip_package(&[("index.apxl", xml.as_bytes())], false)).unwrap();
    let layout = deck.slides()[0].text[0].layout.unwrap();
    assert_eq!(layout.vertical, VerticalAlign::Middle);
    assert_eq!(layout.columns, Some(Columns { count: 2, gap: 0.05 }));
}

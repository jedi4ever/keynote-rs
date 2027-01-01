//! Keynote 4-5 placeholders with a fill (`docs/format/apxl.md`, "Themes and masters").

use keynote::{open_bytes, PathOp};

fn deck(fill: &str, text: &str) -> keynote::Presentation {
    let xml = format!(
        r#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a" key:version="92008102400">
      <sf:stylesheet sfa:ID="S">
        <sf:placeholder-style sfa:ID="P1"><sf:property-map>
          <sf:geometry><sf:geometry><sf:size sfa:w="300" sfa:h="100"/><sf:position sfa:x="34" sfa:y="276"/></sf:geometry></sf:geometry>
          {fill}
        </sf:property-map></sf:placeholder-style>
      </sf:stylesheet>
      <key:slide-list><key:slide>
      <key:body-placeholder sfa:ID="B1"><sf:geometry><sf:size sfa:w="100" sfa:h="100"/><sf:position sfa:x="0" sfa:y="0"/></sf:geometry>
        <sf:style><sf:placeholder-style-ref sfa:IDREF="P1"/></sf:style>
        <key:text><sf:text-storage sf:kind="textbox"><sf:text-body><sf:p>{text}</sf:p></sf:text-body></sf:text-storage></key:text>
      </key:body-placeholder>
      <key:page><sf:layers><sf:layer><sf:drawables><sf:body-placeholder-ref sfa:IDREF="B1"/></sf:drawables></sf:layer></sf:layers></key:page>
      </key:slide></key:slide-list></key:presentation>"#
    );
    open_bytes(iwork_testkit::zip_package(
        &[("index.apxl", xml.as_bytes())],
        false,
    ))
    .unwrap()
}

const WHITE: &str =
    r#"<sf:fill><sf:color xsi:type="sfa:calibrated-white-color-type" sfa:w="1" sfa:a="1"/></sf:fill>"#;

/// A placeholder whose style stores a fill is painted behind its text, at the style's frame.
#[test]
fn a_placeholder_with_a_fill_is_painted_behind_its_text() {
    let deck = deck(WHITE, "text");
    let slide = &deck.slides()[0];
    assert_eq!(slide.shapes.len(), 1, "{:?}", slide.shapes);
    assert!(slide.shapes[0].fill.is_some() && slide.shapes[0].stroke.is_none());
    assert_eq!(slide.shapes[0].path[0], PathOp::Move(34.0, 276.0));
    assert_eq!(slide.shapes[0].path[2], PathOp::Line(334.0, 376.0));
    assert_eq!(slide.text.len(), 1);
}

/// Without a fill, or without text, nothing is painted.
#[test]
fn a_placeholder_without_fill_or_text_paints_nothing() {
    for (fill, text) in [
        ("", "text"),
        ("<sf:fill><sf:null/></sf:fill>", "text"),
        (WHITE, ""),
    ] {
        assert_eq!(deck(fill, text).slides()[0].shapes.len(), 0, "{fill} {text}");
    }
}

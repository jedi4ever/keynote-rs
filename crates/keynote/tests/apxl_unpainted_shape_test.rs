use keynote::open_bytes;

/// A Keynote 5 slide with one 100 x 100 bezier square whose style sets no fill (`sf:null`)
/// and no stroke, holding `text`.
fn unpainted_square(text: &str) -> keynote::Presentation {
    let xml = format!(
        r#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a" key:version="92008102400">
      <sf:stylesheet sfa:ID="S">
        <sf:graphic-style sfa:ID="G1"><sf:property-map>
          <sf:fill><sf:null/></sf:fill>
        </sf:property-map></sf:graphic-style>
      </sf:stylesheet>
      <key:slide-list><key:slide><key:page><sf:layers><sf:layer><sf:drawables>
      <sf:shape><sf:geometry><sf:naturalSize sfa:w="100" sfa:h="100"/><sf:size sfa:w="100" sfa:h="100"/>
        <sf:position sfa:x="462" sfa:y="334"/></sf:geometry>
        <sf:style><sf:graphic-style-ref sfa:IDREF="G1"/></sf:style>
        <sf:path><sf:bezier-path><sf:bezier sfa:path="M 0 0 L 100 0 L 100 100 L 0 100 Z"/></sf:bezier-path></sf:path>
        <sf:text><sf:text-storage sf:kind="textbox"><sf:text-body><sf:p>{text}</sf:p></sf:text-body></sf:text-storage></sf:text>
      </sf:shape>
      </sf:drawables></sf:layer></sf:layers></key:page></key:slide></key:slide-list></key:presentation>"#
    );
    open_bytes(iwork_testkit::zip_package(
        &[("index.apxl", xml.as_bytes())],
        false,
    ))
    .unwrap()
}

#[test]
fn an_empty_unpainted_keynote_5_shape_is_kept_as_an_invisible_shape() {
    // Keynote 6 stores the same object as a shape with no fill (dir 6 `shape-style.key`).
    let deck = unpainted_square("");
    let shapes = &deck.slides()[0].shapes;
    assert_eq!(shapes.len(), 1, "{shapes:?}");
    assert!(shapes[0].fill.is_none() && shapes[0].stroke.is_none());
    assert_eq!(shapes[0].path[0], keynote::PathOp::Move(462.0, 334.0));
}

#[test]
fn an_unpainted_keynote_5_shape_with_text_is_a_text_box() {
    let deck = unpainted_square("hello");
    assert_eq!(deck.slides()[0].shapes.len(), 0);
    assert_eq!(deck.slides()[0].text.len(), 1);
}

//! Keynote 2-5 object facts: `sf:locked="true"` on a drawable, and the graphic style's
//! `reflection` property (`sf:reflect sf:opacity`, `sf:null` for none).

use iwork_testkit::zip_package;
use keynote::open_bytes;

const XML: &[u8] = br#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a" key:version="92008102400">
  <sf:stylesheet sfa:ID="S">
    <sf:graphic-style sfa:ID="G1" sf:ident="imageStyleID"><sf:property-map>
      <sf:reflection><sf:reflect sfa:ID="R0" sf:opacity="0.5"/></sf:reflection>
    </sf:property-map></sf:graphic-style>
    <sf:graphic-style sfa:ID="G2" sf:parent-ident="imageStyleID"><sf:property-map/></sf:graphic-style>
    <sf:graphic-style sfa:ID="G3"><sf:property-map>
      <sf:fill><sf:color sfa:r="1" sfa:g="0" sfa:b="0" sfa:a="1"/></sf:fill>
      <sf:reflection><sf:null/></sf:reflection>
    </sf:property-map></sf:graphic-style>
  </sf:stylesheet>
  <key:slide-list><key:slide><key:page><sf:layers><sf:layer><sf:drawables>
    <sf:media sf:locked="true"><sf:geometry><sf:size sfa:w="100" sfa:h="50"/><sf:position sfa:x="10" sfa:y="20"/></sf:geometry>
      <sf:style><sf:graphic-style-ref sfa:IDREF="G2"/></sf:style>
      <sf:content><sf:image-media><sf:filtered-image><sf:filtered>
      <sf:data sf:path="Data/pic.png"/></sf:filtered></sf:filtered-image></sf:image-media></sf:content></sf:media>
    <sf:shape sf:locked="true"><sf:geometry><sf:naturalSize sfa:w="50" sfa:h="40"/><sf:size sfa:w="50" sfa:h="40"/>
      <sf:position sfa:x="0" sfa:y="0"/></sf:geometry>
      <sf:style><sf:graphic-style-ref sfa:IDREF="G3"/></sf:style></sf:shape>
    <sf:shape><sf:geometry><sf:naturalSize sfa:w="50" sfa:h="40"/><sf:size sfa:w="50" sfa:h="40"/>
      <sf:position sfa:x="0" sfa:y="100"/></sf:geometry>
      <sf:style><sf:graphic-style-ref sfa:IDREF="G1"/></sf:style></sf:shape>
  </sf:drawables></sf:layer></sf:layers></key:page></key:slide></key:slide-list></key:presentation>"#;

#[test]
fn keynote_2_5_reflections_are_inherited_from_the_graphic_style() {
    let deck = open_bytes(zip_package(&[("index.apxl", XML)], false)).unwrap();
    let slide = &deck.slides()[0];
    let picture = slide.media[0].reflection.as_ref().expect("from the parent style");
    assert!((picture.opacity - 0.5).abs() < 1e-9, "{picture:?}");
    assert!(slide.shapes[0].reflection.is_none(), "sf:null is no reflection");
}

#[test]
fn keynote_2_5_locked_attribute_marks_the_object() {
    let deck = open_bytes(zip_package(&[("index.apxl", XML)], false)).unwrap();
    let slide = &deck.slides()[0];
    assert!(slide.media[0].info.locked);
    let shapes: Vec<bool> = slide.shapes.iter().map(|s| s.info.locked).collect();
    assert_eq!(shapes, vec![true, false]);
}

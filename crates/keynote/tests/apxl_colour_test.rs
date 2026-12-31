//! Keynote 2-5 colour models: RGB, grey and device CMYK (ADR 0035).

use iwork_testkit::zip_package;
use keynote::{open_bytes, ColorSpace, Fill};

fn shape_fill(color: &str) -> Option<Fill> {
    let xml = format!(
        r#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a" xmlns:xsi="x" key:version="92008102400">
      <sf:stylesheet sfa:ID="S">
        <sf:graphic-style sfa:ID="G1"><sf:property-map>
          <sf:fill>{color}</sf:fill>
        </sf:property-map></sf:graphic-style>
      </sf:stylesheet>
      <key:slide-list><key:slide><key:page><sf:layers><sf:layer><sf:drawables>
      <sf:shape><sf:geometry><sf:naturalSize sfa:w="50" sfa:h="40"/><sf:size sfa:w="50" sfa:h="40"/>
        <sf:position sfa:x="0" sfa:y="0"/></sf:geometry>
        <sf:style><sf:graphic-style-ref sfa:IDREF="G1"/></sf:style></sf:shape>
      </sf:drawables></sf:layer></sf:layers></key:page></key:slide></key:slide-list></key:presentation>"#
    );
    let deck = open_bytes(zip_package(&[("index.apxl", xml.as_bytes())], false)).unwrap();
    deck.slides()[0].shapes[0].fill.clone()
}

fn rgb(fill: Option<&Fill>) -> [String; 4] {
    let Some(Fill::Color(c)) = fill else {
        panic!("{fill:?}")
    };
    assert_eq!(c.space, ColorSpace::Srgb);
    [c.red, c.green, c.blue, c.alpha].map(|v| format!("{v:.3}"))
}

#[test]
fn device_cmyk_colours_are_read_as_rgb() {
    let cmyk = r#"<sf:color xsi:type="sfa:device-cmyk-color-type" sfa:c="0.5" sfa:m="0" sfa:y="1" sfa:k="0.2" sfa:a="0.5"/>"#;
    assert_eq!(
        rgb(shape_fill(cmyk).as_ref()),
        ["0.400", "0.800", "0.000", "0.500"]
    );
}

#[test]
fn grey_and_rgb_colours_stay_as_they_were() {
    let grey = r#"<sf:color xsi:type="sfa:calibrated-white-color-type" sfa:w="0.25" sfa:a="1"/>"#;
    assert_eq!(
        rgb(shape_fill(grey).as_ref()),
        ["0.250", "0.250", "0.250", "1.000"]
    );
    let red =
        r#"<sf:color xsi:type="sfa:calibrated-rgb-color-type" sfa:r="1" sfa:g="0" sfa:b="0" sfa:a="1"/>"#;
    assert_eq!(
        rgb(shape_fill(red).as_ref()),
        ["1.000", "0.000", "0.000", "1.000"]
    );
}

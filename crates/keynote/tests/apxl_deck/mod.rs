//! Keynote 2-5 test decks: XML builders for themes, masters and page layers.

// Each test file uses a subset of the builders.
#![allow(dead_code)]

use iwork_testkit::zip_package;
use keynote::{open_bytes, Color, Presentation};

pub fn open(body: &str) -> Presentation {
    open_with(body, &[])
}

/// A deck of `body` with the package entries `extra` next to `index.apxl`.
pub fn open_with(body: &str, extra: &[(&str, &[u8])]) -> Presentation {
    let xml = format!(
        r#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a" key:version="92008102400">{body}</key:presentation>"#
    );
    let mut entries = vec![("index.apxl", xml.as_bytes())];
    entries.extend_from_slice(extra);
    open_bytes(zip_package(&entries, false)).unwrap()
}

pub fn picture(path: &str) -> String {
    format!(
        r#"<sf:media><sf:geometry><sf:size sfa:w="20" sfa:h="20"/><sf:position sfa:x="0" sfa:y="0"/></sf:geometry>
  <sf:content><sf:image-media><sf:filtered-image><sf:unfiltered><sf:data sf:path="{path}"/></sf:unfiltered></sf:filtered-image></sf:image-media></sf:content></sf:media>"#
    )
}

pub fn grey(w: f64) -> Color {
    Color {
        red: w,
        green: w,
        blue: w,
        alpha: 1.0,
        ..Color::default()
    }
}

pub const SQUARE: &str = r#"<sf:path><sf:bezier-path><sf:bezier sfa:path="M 0 0 L 100 0 L 100 100 L 0 100 Z"/></sf:bezier-path></sf:path>
  <sf:style><sf:graphic-style-ref sfa:IDREF="G"/></sf:style>"#;

pub fn shape(x: u32, y: u32) -> String {
    format!(
        r#"<sf:shape><sf:geometry><sf:size sfa:w="100" sfa:h="100"/><sf:position sfa:x="{x}" sfa:y="{y}"/></sf:geometry>{SQUARE}</sf:shape>"#
    )
}

pub const STYLES: &str = r#"<sf:stylesheet sfa:ID="S0">
  <sf:graphic-style sfa:ID="G"><sf:property-map><sf:fill><sf:color sfa:r="0" sfa:g="0" sfa:b="1"/></sf:fill></sf:property-map></sf:graphic-style>
  <sf:slide-style sfa:ID="MS" sf:ident="slideStyleID"><sf:property-map>
    <sf:fill><sf:color sfa:r="1" sfa:g="0" sfa:b="0"/></sf:fill></sf:property-map></sf:slide-style>
  <sf:slide-style sfa:ID="OWN" sf:ident="other"><sf:property-map>
    <sf:fill><sf:color sfa:w="0.5"/></sf:fill></sf:property-map></sf:slide-style>
</sf:stylesheet>"#;

pub fn master(layers: &str) -> String {
    format!(
        r#"<key:theme-list><key:theme><key:master-slides><key:master-slide sfa:ID="M" key:name="Photo">
  <key:style-ref sfa:IDREF="MS"/><key:page><sf:layers>{layers}</sf:layers></key:page>
</key:master-slide></key:master-slides></key:theme></key:theme-list>"#
    )
}

pub fn layer(kind: &str, drawables: &str) -> String {
    format!(
        r#"<sf:layer><sf:type><sf:string sfa:string="{kind}"/></sf:type><sf:drawables>{drawables}</sf:drawables></sf:layer>"#
    )
}

pub fn slides(slides: &[&str]) -> String {
    let mut list = String::from("<key:slide-list>");
    for slide in slides {
        list += "<key:slide>";
        list += slide;
        list += r#"<key:master-ref sfa:IDREF="M"/></key:slide>"#;
    }
    list + "</key:slide-list>"
}

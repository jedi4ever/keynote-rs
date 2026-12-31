//! Text delivered paragraph by paragraph and decoded directions on the page: built text
//! marks its paragraphs (`data-p`, `data-lv`) and `data-anim` carries delivery, chunk and
//! direction for the viewer's present mode (ADR 0034).

use iwork_testkit::zip_package;
use keynote_render::keynote::{open_bytes, Presentation};

fn deck(chunking: &str, chunks: &str) -> Presentation {
    let xml = format!(
        r#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a"><key:slide-list>
  <key:slide><key:stylesheet><sf:styles><sf:slide-style><sf:property-map><sf:transition>
    <sf:transition-attributes key:type="apple:push"><key:direction><key:number sfa:number="10"/></key:direction>
    </sf:transition-attributes></sf:transition></sf:property-map></sf:slide-style></sf:styles></key:stylesheet>
  <key:page><sf:layers><sf:layer><sf:drawables>
    <sf:shape sfa:ID="box"><sf:geometry><sf:size sfa:w="300" sfa:h="150"/><sf:position sfa:x="10" sfa:y="20"/></sf:geometry>
    <sf:text><sf:text-storage><sf:text-body><sf:p>One</sf:p><sf:p sf:list-level="2">One a</sf:p><sf:p>Two</sf:p></sf:text-body></sf:text-storage></sf:text></sf:shape>
    <sf:shape><sf:geometry><sf:size sfa:w="200" sfa:h="50"/><sf:position sfa:x="10" sfa:y="290"/></sf:geometry>
    <sf:text><sf:text-storage><sf:text-body><sf:p>Static</sf:p></sf:text-body></sf:text-storage></sf:text></sf:shape>
  </sf:drawables></sf:layer></sf:layers></key:page>
  <key:events><key:build sfa:ID="b1" key:chunking="{chunking}" key:duration="0.5"><key:info-ref sfa:IDREF="box"/>
    <key:style key:type="apple:movein"><key:animationType><key:number sfa:number="1"/></key:animationType>
    <key:direction><key:number sfa:number="12"/></key:direction>
    <key:animationInterchunkAuto><key:number sfa:number="1"/></key:animationInterchunkAuto>
    <key:animationInterchunkDelay><key:number sfa:number="0.25"/></key:animationInterchunkDelay></key:style>
  </key:build></key:events><key:build-chunks>{chunks}</key:build-chunks></key:slide>
  </key:slide-list></key:presentation>"#
    );
    open_bytes(zip_package(&[("index.apxl", xml.as_bytes())], false)).unwrap()
}

fn html(deck: &Presentation) -> String {
    keynote_render::slide_html(deck, 0, &|e| e.to_owned()).replace("&quot;", "\"")
}

#[test]
fn built_text_marks_each_paragraph_with_its_index_and_level() {
    let html = html(&deck("2", ""));
    for (index, level, text) in [(0, 0, "One"), (1, 1, "One a"), (2, 0, "Two")] {
        let start = html
            .find(&format!("<p data-p=\"{index}\" data-lv=\"{level}\""))
            .unwrap_or_else(|| panic!("{html}"));
        assert!(html[start..].contains(text), "{html}");
    }
    // Text no build animates is left as it was.
    assert_eq!(html.matches("data-p=").count(), 3, "{html}");
}

#[test]
fn the_anim_data_carries_delivery_interchunk_timing_and_directions() {
    let html = html(&deck("2", ""));
    assert!(
        html.contains("\"t\":{\"e\":\"push\",\"n\":\"apple:push\",\"d\":1,\"w\":0,\"a\":false,\"r\":\"lr\"}"),
        "{html}"
    );
    assert!(
        html.contains("\"g\":\"click\",\"r\":\"tb\",\"p\":\"group\",\"i\":0.25}"),
        "{html}"
    );
    let bullets = self::html(&deck("1", ""));
    assert!(bullets.contains("\"p\":\"para\""), "{bullets}");
}

#[test]
fn chunks_carry_their_place_among_the_build_s_chunks() {
    let chunk = r#"<key:build-chunk key:duration="-1" key:delay="-1" key:auto-defers-to-parent="true"><key:parent-build-ref sfa:IDREF="b1"/></key:build-chunk>"#;
    let html = html(&deck("1", &chunk.repeat(2)));
    assert!(html.contains("\"p\":\"para\",\"c\":[0,2]}"), "{html}");
    assert!(
        html.contains("\"g\":\"after\",\"r\":\"tb\",\"p\":\"para\",\"c\":[1,2]}"),
        "{html}"
    );
}

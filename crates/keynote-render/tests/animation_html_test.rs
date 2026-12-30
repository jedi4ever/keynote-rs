//! Transitions and builds in the HTML page (for the viewer's present mode), the info pane and
//! Markdown.

use iwork_testkit::zip_package;
use keynote_render::keynote::{open_bytes, Presentation};

const XML: &str = r#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a"><key:slide-list>
  <key:slide><key:stylesheet><sf:styles><sf:slide-style><sf:property-map><sf:transition>
    <sf:transition-attributes key:type="apple:push"><key:animationDuration><key:number sfa:number="1.5"/></key:animationDuration>
    </sf:transition-attributes></sf:transition></sf:property-map></sf:slide-style></sf:styles></key:stylesheet>
  <key:page><sf:layers><sf:layer><sf:drawables>
    <sf:shape sfa:ID="box"><sf:geometry><sf:size sfa:w="200" sfa:h="50"/><sf:position sfa:x="10" sfa:y="20"/></sf:geometry>
    <sf:text><sf:text-storage><sf:text-body><sf:p>Built</sf:p></sf:text-body></sf:text-storage></sf:text></sf:shape>
    <sf:shape><sf:geometry><sf:size sfa:w="200" sfa:h="50"/><sf:position sfa:x="10" sfa:y="90"/></sf:geometry>
    <sf:text><sf:text-storage><sf:text-body><sf:p>Static</sf:p></sf:text-body></sf:text-storage></sf:text></sf:shape>
  </sf:drawables></sf:layer></sf:layers></key:page>
  <key:events><key:build key:chunking="0" key:duration="0.5"><key:info-ref sfa:IDREF="box"/>
    <key:style key:type="apple:dissolve"><key:animationType><key:number sfa:number="1"/></key:animationType></key:style>
  </key:build></key:events></key:slide>
  <key:slide/></key:slide-list></key:presentation>"#;

fn deck() -> Presentation {
    open_bytes(zip_package(&[("index.apxl", XML.as_bytes())], false)).unwrap()
}

#[test]
fn a_slide_with_builds_carries_them_for_the_viewer_and_wraps_their_objects() {
    let deck = deck();
    let html = keynote_render::slide_html(&deck, 0, &|e| e.to_owned());
    let data = "data-anim=\"{&quot;t&quot;:{&quot;e&quot;:&quot;push&quot;,&quot;n&quot;:&quot;apple:push&quot;,&quot;d&quot;:1.5,&quot;w&quot;:0,&quot;a&quot;:false},\
&quot;b&quot;:[{&quot;l&quot;:[&quot;t0&quot;],&quot;k&quot;:&quot;in&quot;,&quot;e&quot;:&quot;dissolve&quot;,&quot;d&quot;:0.5,&quot;w&quot;:0,&quot;g&quot;:&quot;click&quot;}]}\"";
    assert!(html.contains(data), "{html}");
    // Only the built object is wrapped; the page without the viewer shows every object.
    let wrapped = html.matches("<div class=\"layer\" data-layer=").count();
    assert_eq!(wrapped, 1, "{html}");
    assert!(html.contains("<div class=\"layer\" data-layer=\"t0\" style=\"display:contents\">"));
    // A slide without transition or builds has neither.
    let plain = keynote_render::slide_html(&deck, 1, &|e| e.to_owned());
    assert!(
        !plain.contains("data-anim") && !plain.contains("data-layer"),
        "{plain}"
    );
}

#[test]
fn info_pane_and_markdown_list_the_transition_and_builds() {
    let deck = deck();
    let html = keynote_render::slide_html(&deck, 0, &|e| e.to_owned());
    let meta = &html[html.find("slide-meta").unwrap()..];
    assert!(
        meta.contains("<dt>Transition</dt><dd>Push (apple:push), 1.5 s</dd>"),
        "{meta}"
    );
    assert!(
        meta.contains("<li>In: Dissolve (apple:dissolve), text 1, on click, 0.5 s</li>"),
        "{meta}"
    );
    let markdown = keynote_render::deck_markdown(&deck, "Deck", &|e| e.to_owned());
    assert!(
        markdown.contains(
            "_Transition: Push (apple:push), 1.5 s. Builds: In: Dissolve (apple:dissolve), text 1, on click, 0.5 s._"
        ),
        "{markdown}"
    );
}

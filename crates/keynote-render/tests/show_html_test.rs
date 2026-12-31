//! Show settings and slide groups on the viewer page (ADR 0044): the deck carries its show
//! settings for present mode, each frame its outline level, the info pane both.

use iwork_testkit::zip_package;
use keynote::open_bytes;

const XML: &[u8] = br#"<key:presentation xmlns:key="k" xmlns:sfa="a" key:version="92008102400"
  key:play-mode="interactive" key:kiosk-slide-delay="5" key:kiosk-build-delay="2.5" key:mode="once">
  <key:slide-list><key:slide sfa:ID="a" key:depth="0"/><key:slide sfa:ID="b" key:depth="1"/>
  </key:slide-list></key:presentation>"#;

fn deck() -> keynote::Presentation {
    open_bytes(zip_package(&[("index.apxl", XML)], false)).unwrap()
}

#[test]
fn the_deck_carries_its_show_settings_for_present_mode() {
    let deck = deck();
    let page = keynote_render::deck_html(&deck, "Talk", &|e| e.to_owned());
    let attribute = keynote_render::deck_attributes(&deck);
    assert_eq!(
        attribute,
        " data-show=\"{&quot;kind&quot;:&quot;normal&quot;,&quot;loop&quot;:false,&quot;slide&quot;:5,&quot;build&quot;:2.5}\""
    );
    assert!(
        page.contains(&format!("<main class=\"deck\"{attribute}>")),
        "{page}"
    );
}

#[test]
fn a_deck_without_settings_carries_none() {
    let xml = br#"<key:presentation xmlns:key="k" xmlns:sfa="a"><key:slide-list/></key:presentation>"#;
    let deck = open_bytes(zip_package(&[("index.apxl", xml)], false)).unwrap();
    assert_eq!(keynote_render::deck_attributes(&deck), "");
}

#[test]
fn an_indented_slide_names_its_level_on_the_frame_and_in_the_info_pane() {
    let deck = deck();
    let first = keynote_render::slide_html(&deck, 0, &|e| e.to_owned());
    let second = keynote_render::slide_html(&deck, 1, &|e| e.to_owned());
    assert!(!first.contains("data-depth"), "{first}");
    assert!(second.contains(" data-depth=\"1\""), "{second}");
    assert!(second.contains("--depth:1;"), "{second}");
    assert!(
        second.contains("<dt>Outline level</dt><dd>1 (in the group of slide 1)</dd>"),
        "{second}"
    );
    assert!(first.contains("<dt>Show type</dt><dd>normal</dd>"), "{first}");
    assert!(
        first.contains("<dt>Self-playing delays</dt><dd>5 s per slide, 2.5 s per build</dd>"),
        "{first}"
    );
    assert!(
        first.contains("<dt>Format version</dt><dd>92008102400</dd>"),
        "{first}"
    );
}

//! Print pages shrink text to fit like the viewer does: without a script the text of a
//! shrink-to-fit box (often a title) printed at its full size.

use iwork_testkit::zip_package;
use keynote_render::prelude::*;

const XML: &[u8] = br#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a"><key:slide-list>
  <key:slide><key:bullets><key:headline key:depth="0"><key:text><sf:text-storage><sf:text-body>
    <sf:layout><sf:p>Hello</sf:p></sf:layout></sf:text-body></sf:text-storage></key:text></key:headline>
  </key:bullets></key:slide></key:slide-list></key:presentation>"#;

#[test]
fn print_page_runs_the_shrink_script() {
    let deck = open_bytes(zip_package(&[("index.apxl", XML)], false)).unwrap();
    let print = deck.to_print_html();
    assert!(print.contains(".box[data-shrink]"), "{print}");
    assert!(print.contains("<script>"), "{print}");
}

/// An object hanging over a slide's right edge made Chrome shrink every printed page to
/// fit it (clipping does not stop that; size containment does).
#[test]
fn print_frames_are_size_contained() {
    let deck = open_bytes(zip_package(&[("index.apxl", XML)], false)).unwrap();
    let print = deck.to_print_html();
    assert!(print.contains("break-after:page;contain:size;"), "{print}");
}

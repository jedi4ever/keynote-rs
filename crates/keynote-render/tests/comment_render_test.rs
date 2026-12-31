//! Comments in the page (ADR 0043): a marker per comment at its stored place (shown by the
//! viewer, never printed), the list with author and time in the info pane, and Markdown.

use iwork_testkit::zip_package;
use keynote_render::keynote::open_bytes;

fn deck() -> keynote_render::keynote::Presentation {
    let xml = r#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a" key:version="92008102400">
      <sf:stylesheet sfa:ID="S">
        <sf:graphic-style sfa:ID="G1"><sf:property-map><sf:fill>
          <sf:color sfa:r="1" sfa:g="0.94" sfa:b="0.42" sfa:a="1"/>
        </sf:fill></sf:property-map></sf:graphic-style>
      </sf:stylesheet>
      <key:slide-list><key:slide><key:sticky-notes><sf:sticky-note>
        <sf:geometry><sf:size sfa:w="270" sfa:h="110"/><sf:position sfa:x="563" sfa:y="491"/></sf:geometry>
        <sf:style><sf:graphic-style-ref sfa:IDREF="G1"/></sf:style>
        <sf:text><sf:text-storage><sf:text-body><sf:p>Check &lt;this&gt;</sf:p></sf:text-body></sf:text-storage></sf:text>
      </sf:sticky-note></key:sticky-notes></key:slide></key:slide-list></key:presentation>"#;
    open_bytes(zip_package(&[("index.apxl", xml.as_bytes())], false)).unwrap()
}

#[test]
fn a_comment_gets_a_numbered_marker_at_its_frame_in_its_colour() {
    let html = keynote_render::slide_html(&deck(), 0, &|e| e.to_owned());
    let marker = "<div class=\"comment\" style=\"left:563px;top:491px;width:270px;height:110px;--c:rgba(255,240,107,1)\">\
<span class=\"comment-pin\" title=\"Check &lt;this&gt;\">1</span></div>";
    assert!(html.contains(marker), "{html}");
    // Printing (STYLE alone) hides markers; the viewer's CSS shows them, C switches.
    assert!(keynote_render::STYLE.contains(".comment{display:none}"));
    assert!(keynote_render::VIEWER_CSS.contains("body.no-comments .comment"));
}

#[test]
fn the_info_pane_and_markdown_list_the_comments() {
    let deck = deck();
    let html = keynote_render::slide_html(&deck, 0, &|e| e.to_owned());
    let meta = &html[html.find("slide-meta").unwrap()..];
    assert!(
        meta.contains("<h3>Comments</h3><ol class=\"comments\">"),
        "{meta}"
    );
    assert!(meta.contains("<p>Check &lt;this&gt;</p>"), "{meta}");
    let markdown = keynote_render::deck_markdown(&deck, "Deck", &|e| e.to_owned());
    assert!(markdown.contains("Comments:\n\n> Check <this>  \n"), "{markdown}");
}

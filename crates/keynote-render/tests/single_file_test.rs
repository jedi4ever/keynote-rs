//! One self-contained HTML file: pictures, movies and the viewer script inlined.

use iwork_testkit::zip_package;
use keynote_render::prelude::*;

const XML: &[u8] = br#"<key:presentation xmlns:key="k" xmlns:sf="s"><key:slide-list>
  <key:slide><key:page><sf:layers><sf:layer><sf:drawables><sf:media><sf:content><sf:image-media>
    <sf:filtered-image><sf:filtered><sf:data sf:path="Data/pic.png"/></sf:filtered></sf:filtered-image>
  </sf:image-media></sf:content></sf:media></sf:drawables></sf:layer></sf:layers></key:page></key:slide>
  <key:slide/></key:slide-list></key:presentation>"#;

fn deck() -> Presentation {
    let entries: [(&str, &[u8]); 2] = [("index.apxl", XML), ("Data/pic.png", b"\x89PNG")];
    open_bytes(zip_package(&entries, false)).unwrap()
}

#[test]
fn pictures_and_the_viewer_are_inlined() {
    let page = deck().to_single_file_html();
    assert!(
        page.html.contains("src=\"data:image/png;base64,iVBORw==\""),
        "{}",
        page.html
    );
    assert!(!page.html.contains("media/"), "no links to a media folder");
    assert!(!page.html.contains("src=\"viewer.js\""));
    assert!(page.html.contains(&keynote_render::VIEWER_JS[..40]));
    assert_eq!((page.inlined_bytes, page.movie_bytes), (4, 0));
}

#[test]
fn options_choose_the_slides() {
    let page = deck()
        .to_single_file_html_with(&ExportOptions::default().slides(2..=2))
        .unwrap();
    assert!(!page.html.contains("data:image/") && page.html.contains("id=\"s2\""));
    assert_eq!(page.inlined_bytes, 0, "slide 2 uses no picture");
    assert!(deck()
        .to_single_file_html_with(&ExportOptions::default().slides(3..))
        .is_err());
}

#[test]
fn base64_pads_like_rfc_4648() {
    assert_eq!(keynote_render::data_uri("a.png", b""), "data:image/png;base64,");
    assert_eq!(
        keynote_render::data_uri("a.gif", b"f"),
        "data:image/gif;base64,Zg=="
    );
    assert_eq!(
        keynote_render::data_uri("a.mov", b"foob"),
        "data:video/quicktime;base64,Zm9vYg=="
    );
    assert_eq!(
        keynote_render::data_uri("x", b"foobar"),
        "data:application/octet-stream;base64,Zm9vYmFy"
    );
}

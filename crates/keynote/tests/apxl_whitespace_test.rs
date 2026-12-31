//! Keynote 2-5 text bodies formatted by hand: whitespace holding a line feed between
//! elements is the file's indentation, not text (ADR 0039).

use iwork_testkit::zip_package;
use keynote::open_bytes;

fn texts(body: &str) -> Vec<String> {
    let xml = format!(
        r#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a" key:version="92008102400">
      <key:slide-list><key:slide><key:page><sf:layers><sf:layer><sf:drawables>
      <sf:shape><sf:text><sf:text-storage><sf:text-body>{body}</sf:text-body></sf:text-storage></sf:text></sf:shape>
      </sf:drawables></sf:layer></sf:layers></key:page></key:slide></key:slide-list></key:presentation>"#
    );
    let deck = open_bytes(zip_package(&[("index.apxl", xml.as_bytes())], false)).unwrap();
    deck.slides()[0].text[0]
        .styled
        .iter()
        .map(keynote::Paragraph::text)
        .collect()
}

/// Keynote's own thumbnail of dir 5 `styles.key` shows such a paragraph on one line, the two
/// spans a space apart, with no empty line above.
#[test]
fn indentation_between_spans_is_one_space_and_none_at_the_ends() {
    let body = "<sf:p>\n    <sf:span>another</sf:span>\n    <sf:span>text</sf:span>\n  </sf:p>";
    assert_eq!(texts(body), vec!["another text"]);
}

#[test]
fn indentation_next_to_a_space_adds_none() {
    let body = "<sf:p><sf:span>lists </sf:span>\n    <sf:span>Really</sf:span>\n</sf:p>";
    assert_eq!(texts(body), vec!["lists Really"]);
}

#[test]
fn spaces_without_a_line_feed_and_tabs_stay() {
    let body = "<sf:p>a  b<sf:tab/>c <sf:span>d</sf:span></sf:p>";
    assert_eq!(texts(body), vec!["a  b\tc d"]);
}

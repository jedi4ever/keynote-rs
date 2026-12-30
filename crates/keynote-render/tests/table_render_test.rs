//! Tables: cell picture fills are exported and painted.

use iwork_testkit::zip_package;
use keynote_render::prelude::*;
use keynote_render::used_entries;

const XML: &[u8] = br#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a"><key:slide-list>
  <key:slide><key:page><sf:layers><sf:layer><sf:drawables><sf:tabular-info>
  <sf:geometry><sf:size sfa:w="100" sfa:h="20"/><sf:position sfa:x="0" sfa:y="0"/></sf:geometry>
  <sf:tabular-model><sf:grid sf:numrows="1" sf:numcols="1"><sf:datasource>
  <sf:g sf:ct="0" sf:s="paper"/></sf:datasource></sf:grid></sf:tabular-model></sf:tabular-info>
  <sf:cell-style sfa:ID="paper"><sf:property-map><sf:fill><sf:textured-fill sf:technique="tile">
  <sf:filtered-image><sf:unfiltered><sf:data sf:path="paper.jpg"/></sf:unfiltered></sf:filtered-image>
  </sf:textured-fill></sf:fill></sf:property-map></sf:cell-style>
  </sf:drawables></sf:layer></sf:layers></key:page></key:slide></key:slide-list></key:presentation>"#;

#[test]
fn cell_picture_fills_are_used_entries_and_backgrounds() {
    let entries: [(&str, &[u8]); 2] = [("index.apxl", XML), ("paper.jpg", b"\xff\xd8")];
    let mut deck = open_bytes(zip_package(&entries, false)).unwrap();
    assert!(used_entries(&deck).contains("paper.jpg"));
    let page = deck.to_single_file_html();
    assert!(
        page.html.contains("url('data:image/jpeg;base64,"),
        "{}",
        page.html
    );
}

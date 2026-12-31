//! Document facts: title, authors, keywords, comment (ADR 0039).

use iwork_testkit::zip_package;
use keynote::{open_bytes, DocumentInfo};

#[test]
fn keynote_2_5_metadata_holds_title_authors_keywords_and_comment() {
    let xml = br#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a" key:version="92008102400">
      <key:metadata><key:title><key:string sfa:string="A &amp; B"/></key:title>
      <key:keywords><key:string sfa:string="metadata, test"/></key:keywords>
      <key:authors><key:string sfa:string="Someone"/></key:authors>
      <key:comment><key:string sfa:string="Fine."/></key:comment></key:metadata>
      <key:slide-list/></key:presentation>"#;
    let deck = open_bytes(zip_package(&[("index.apxl", xml)], false)).unwrap();
    assert_eq!(
        deck.info(),
        &DocumentInfo {
            title: Some("A & B".into()),
            authors: Some("Someone".into()),
            keywords: Some("metadata, test".into()),
            comment: Some("Fine.".into()),
        }
    );
}

#[test]
fn a_deck_without_metadata_has_no_facts() {
    let xml = br#"<key:presentation xmlns:key="k" xmlns:sfa="a"><key:slide-list/></key:presentation>"#;
    let deck = open_bytes(zip_package(&[("index.apxl", xml)], false)).unwrap();
    assert!(deck.info().is_empty());
}

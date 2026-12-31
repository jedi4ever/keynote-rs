//! `kn info` prints the document's own facts when the deck stores them (ADR 0039).

use std::process::Command;

use iwork_testkit::zip_package;

#[test]
fn info_prints_title_authors_keywords_and_comment() {
    let xml = br#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a" key:version="92008102400">
      <key:metadata><key:title><key:string sfa:string="Talk"/></key:title>
      <key:authors><key:string sfa:string="Someone"/></key:authors>
      <key:keywords><key:string sfa:string="one, two"/></key:keywords>
      <key:comment><key:string sfa:string="Draft."/></key:comment></key:metadata>
      <key:slide-list/></key:presentation>"#;
    let path = std::env::temp_dir().join(format!("kn-info-facts-{}.key", std::process::id()));
    std::fs::write(&path, zip_package(&[("index.apxl", xml)], false)).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_kn"))
        .args(["info", path.to_str().unwrap()])
        .output()
        .expect("kn runs");
    std::fs::remove_file(&path).unwrap();
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success());
    for line in [
        "title: Talk",
        "authors: Someone",
        "keywords: one, two",
        "comment: Draft.",
    ] {
        assert!(text.lines().any(|l| l == line), "{line} missing: {text}");
    }
}

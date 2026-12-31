//! `kn text --comments`: comments with their place, author and time (ADR 0043).

use std::process::Command;

fn kn(args: &[&str]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_kn"))
        .args(args)
        .output()
        .expect("kn runs");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).into_owned()
}

/// A Keynote 5 slide with a text box and a yellow sticky note at (563, 491), 270 x 110.
fn deck() -> std::path::PathBuf {
    let xml = r#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a" key:version="92008102400">
      <sf:stylesheet sfa:ID="S">
        <sf:graphic-style sfa:ID="G1"><sf:property-map><sf:fill>
          <sf:color sfa:r="1" sfa:g="0.94" sfa:b="0.42" sfa:a="1"/>
        </sf:fill></sf:property-map></sf:graphic-style>
      </sf:stylesheet>
      <key:slide-list><key:slide><key:page><sf:layers><sf:layer><sf:drawables>
        <sf:shape><sf:geometry><sf:size sfa:w="300" sfa:h="80"/><sf:position sfa:x="50" sfa:y="60"/></sf:geometry>
        <sf:text><sf:text-storage sf:kind="textbox"><sf:text-body><sf:p>Slide text</sf:p></sf:text-body></sf:text-storage></sf:text>
        </sf:shape></sf:drawables></sf:layer></sf:layers></key:page>
        <key:sticky-notes><sf:sticky-note>
        <sf:geometry><sf:size sfa:w="270" sfa:h="110"/><sf:position sfa:x="563" sfa:y="491"/></sf:geometry>
        <sf:style><sf:graphic-style-ref sfa:IDREF="G1"/></sf:style>
        <sf:text><sf:text-storage><sf:text-body><sf:p>Check the figure</sf:p></sf:text-body></sf:text-storage></sf:text>
      </sf:sticky-note></key:sticky-notes></key:slide></key:slide-list></key:presentation>"#;
    let bytes = iwork_testkit::zip_package(&[("index.apxl", xml.as_bytes())], false);
    let path = std::env::temp_dir().join(format!("kn-comments-{}.key", std::process::id()));
    std::fs::write(&path, bytes).unwrap();
    path
}

#[test]
fn text_prints_comments_with_their_frame_on_request() {
    let path = deck();
    let file = path.to_str().unwrap();
    let plain = kn(&["text", "--comments", file]);
    assert!(plain.contains("comment:\nCheck the figure\n"), "{plain}");
    let framed = kn(&["text", "--comments", "--frames", file]);
    assert!(
        framed.contains("comment:\n[frame 563 491 270 110]\nCheck the figure\n"),
        "{framed}"
    );
    assert!(
        !kn(&["text", file]).contains("Check the figure"),
        "comments only on request"
    );
    std::fs::remove_file(path).ok();
}

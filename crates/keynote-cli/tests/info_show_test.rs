//! `kn info` prints the show settings, slide groups and document facts (ADR 0044).

use std::process::Command;

use iwork_testkit::zip_package;

fn info(entries: &[(&str, &[u8])], tag: &str) -> String {
    let path = std::env::temp_dir().join(format!("kn-info-show-{tag}-{}.key", std::process::id()));
    std::fs::write(&path, zip_package(entries, false)).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_kn"))
        .args(["info", path.to_str().unwrap()])
        .output()
        .expect("kn runs");
    std::fs::remove_file(&path).unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn has(text: &str, line: &str) {
    assert!(text.lines().any(|l| l == line), "`{line}` missing:\n{text}");
}

#[test]
fn info_prints_the_show_settings_groups_and_facts() {
    let xml = br#"<key:presentation xmlns:key="k" xmlns:sfa="a" key:version="92008102400"
      key:play-mode="interactive" key:kiosk-slide-delay="5" key:kiosk-build-delay="2"
      key:mode="once" key:idle-timer-active="false"><key:size sfa:w="1024" sfa:h="768"/><key:slide-list>
      <key:slide sfa:ID="a" key:depth="0"/><key:slide sfa:ID="b" key:depth="1"/>
      <key:slide sfa:ID="c" key:depth="2"/><key:slide sfa:ID="d" key:depth="0"/>
      </key:slide-list></key:presentation>"#;
    let history = b"<plist><array><string>M5.0</string><string>M5.1</string></array></plist>";
    let text = info(
        &[("index.apxl", xml), ("buildVersionHistory.plist", history)],
        "settings",
    );
    for line in [
        "slide size: 1024 x 768 pt",
        "format version: 92008102400",
        "build history: M5.0, M5.1",
        "show type: normal",
        "loop: no",
        "self-playing slide delay: 5 s",
        "self-playing build delay: 2 s",
        "restart when idle: no",
        "indented slides: 2 (deepest level 2)",
    ] {
        has(&text, line);
    }
}

#[test]
fn info_lists_show_values_it_cannot_decode() {
    let xml = br#"<key:presentation xmlns:key="k" xmlns:sfa="a" key:play-mode="kiosk"><key:slide-list/></key:presentation>"#;
    let text = info(&[("index.apxl", xml)], "unread");
    has(&text, "show setting not decoded: key:play-mode = kiosk");
    assert!(!text.contains("show type:"), "{text}");
}

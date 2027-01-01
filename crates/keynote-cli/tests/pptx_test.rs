//! `kn pptx`: the deck as a PowerPoint file (level 1: static slides, ADR 0049).

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;

use iwork_testkit::zip_package;

const PNG: &[u8] = &[
    137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1, 8, 0, 0, 0, 0, 58,
    126, 155, 85, 0, 0, 0, 10, 73, 68, 65, 84, 8, 215, 99, 104, 0, 0, 0, 130, 0, 129, 221, 67, 106, 244, 0,
    0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
];

fn picture(path: &str) -> String {
    format!(
        r#"<sf:media><sf:geometry><sf:size sfa:w="40" sfa:h="30"/><sf:position sfa:x="10" sfa:y="10"/></sf:geometry>
  <sf:content><sf:image-media><sf:filtered-image><sf:unfiltered><sf:data sf:path="{path}"/></sf:unfiltered></sf:filtered-image></sf:image-media></sf:content></sf:media>"#
    )
}

fn slide(drawables: &str) -> String {
    format!("<key:slide><key:page><sf:layers><sf:layer><sf:drawables>{drawables}</sf:drawables></sf:layer></sf:layers></key:page></key:slide>")
}

/// A folder holding a two-slide deck: a picture and a text box, then a picture that is not
/// in the file.
fn scene(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("kn-pptx-test-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let text = r#"<sf:shape><sf:geometry><sf:size sfa:w="300" sfa:h="80"/><sf:position sfa:x="100" sfa:y="100"/></sf:geometry>
  <sf:text><sf:text-storage><sf:text-body><sf:p>first box</sf:p></sf:text-body></sf:text-storage></sf:text></sf:shape>"#;
    let xml = format!(
        r#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a"><key:size sfa:w="1024" sfa:h="768"/><key:slide-list>{}{}</key:slide-list></key:presentation>"#,
        slide(&format!("{}{text}", picture("pic.png"))),
        slide(&picture("gone.png"))
    );
    let entries: [(&str, &[u8]); 2] = [("index.apxl", xml.as_bytes()), ("pic.png", PNG)];
    std::fs::write(dir.join("talk.key"), zip_package(&entries, false)).unwrap();
    dir
}

fn kn(args: &[&str]) -> (i32, String, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_kn"))
        .args(args)
        .output()
        .unwrap();
    let text = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
    (
        output.status.code().unwrap_or(-1),
        text(&output.stdout),
        text(&output.stderr),
    )
}

fn parts(file: &Path) -> Vec<(String, Vec<u8>)> {
    let mut zip = zip::ZipArchive::new(std::fs::File::open(file).unwrap()).unwrap();
    (0..zip.len())
        .map(|i| {
            let mut entry = zip.by_index(i).unwrap();
            let mut body = Vec::new();
            entry.read_to_end(&mut body).unwrap();
            (entry.name().unwrap().to_string(), body)
        })
        .collect()
}

#[test]
fn every_slide_becomes_a_slide_of_the_pptx_and_losses_are_one_line() {
    let dir = scene("all");
    let deck = dir.join("talk.key");
    let (code, stdout, stderr) = kn(&["pptx", deck.to_str().unwrap()]);
    assert_eq!(code, 0, "{stderr}");
    let out = dir.join("talk.pptx");
    assert_eq!(stdout, format!("{}: 2 slides\n", out.display()));
    assert_eq!(stderr, "kn pptx: not carried over: 1 picture not in the file\n");
    let parts = parts(&out);
    let names: Vec<&str> = parts.iter().map(|(n, _)| n.as_str()).collect();
    assert!(names.contains(&"ppt/slides/slide2.xml"), "{names:?}");
    assert_eq!(names.iter().filter(|n| n.starts_with("ppt/media/")).count(), 1);
    let first = &parts
        .iter()
        .find(|(n, _)| n == "ppt/slides/slide1.xml")
        .unwrap()
        .1;
    let xml = String::from_utf8_lossy(first);
    assert!(xml.contains("<a:t>first box</a:t>"), "{xml}");
    assert!(xml.contains("<p:pic>"));
}

#[test]
fn only_the_slides_asked_for_go_to_the_named_file() {
    let dir = scene("some");
    let deck = dir.join("talk.key");
    let out = dir.join("first.pptx");
    let (code, stdout, stderr) = kn(&[
        "pptx",
        "--slides",
        "1",
        "-o",
        out.to_str().unwrap(),
        deck.to_str().unwrap(),
    ]);
    assert_eq!(code, 0, "{stderr}");
    assert_eq!(stdout, format!("{}: 1 slides\n", out.display()));
    assert_eq!(stderr, "", "nothing left out of slide 1");
    assert!(!parts(&out).iter().any(|(n, _)| n == "ppt/slides/slide2.xml"));
}

#[test]
fn usage_errors_name_the_problem() {
    let (code, _, stderr) = kn(&["pptx"]);
    assert_eq!(code, 2, "{stderr}");
    assert!(stderr.contains("needs a FILE"), "{stderr}");
    let (code, _, stderr) = kn(&["pptx", "--bold", "x.key"]);
    assert_eq!(code, 2);
    assert!(stderr.contains("unknown option `--bold`"), "{stderr}");
    let (code, stdout, _) = kn(&["pptx", "--help"]);
    assert_eq!(code, 0);
    assert!(stdout.contains("not carried over"), "{stdout}");
}

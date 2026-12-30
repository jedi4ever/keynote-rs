//! `kn html`: the folder, the print page and `--single-file`.

use std::process::Command;

use iwork_testkit::zip_package;

const XML: &[u8] = br#"<key:presentation xmlns:key="k" xmlns:sf="s"><key:slide-list>
  <key:slide><key:page><sf:layers><sf:layer><sf:drawables><sf:media><sf:content><sf:image-media>
    <sf:filtered-image><sf:filtered><sf:data sf:path="Data/pic.png"/></sf:filtered></sf:filtered-image>
  </sf:image-media></sf:content></sf:media></sf:drawables></sf:layer></sf:layers></key:page></key:slide>
  </key:slide-list></key:presentation>"#;

fn kn(args: &[&str]) -> (i32, String, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_kn"))
        .args(args)
        .output()
        .unwrap();
    (
        output.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

/// A deck with one picture in a fresh folder of its own.
fn deck(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("kn-html-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let entries: [(&str, &[u8]); 2] = [("index.apxl", XML), ("Data/pic.png", b"\x89PNG")];
    std::fs::write(dir.join("talk.key"), zip_package(&entries, false)).unwrap();
    dir
}

#[test]
fn single_file_inlines_pictures_and_the_viewer() {
    let dir = deck("single");
    let key = dir.join("talk.key");
    let (code, out, err) = kn(&["html", "--single-file", key.to_str().unwrap()]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("talk.html: 1 slides"), "{out}");
    let html = std::fs::read_to_string(dir.join("talk.html")).unwrap();
    assert!(html.contains("data:image/png;base64,"), "picture inlined");
    assert!(!html.contains("media/") && !html.contains("src=\"viewer.js\""));
    assert!(!dir.join("talk.html").is_dir() && !dir.join("media").exists());
    let other = dir.join("other.html");
    let (code, ..) = kn(&[
        "html",
        "--single-file",
        "-o",
        other.to_str().unwrap(),
        key.to_str().unwrap(),
    ]);
    assert_eq!(code, 0);
    assert!(other.is_file());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn single_file_does_not_combine_with_folder_options() {
    let dir = deck("combine");
    let key = dir.join("talk.key");
    for extra in ["--print", "--thumbnails"] {
        let (code, _, err) = kn(&["html", "--single-file", extra, key.to_str().unwrap()]);
        assert_eq!(code, 2, "{extra}: {err}");
        assert!(err.contains("Usage: kn html"), "{err}");
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_folder_holds_the_page_media_and_print_page() {
    let dir = deck("folder");
    let key = dir.join("talk.key");
    let out_dir = dir.join("out");
    let (code, out, _) = kn(&[
        "html",
        "--print",
        "-o",
        out_dir.to_str().unwrap(),
        key.to_str().unwrap(),
    ]);
    assert_eq!(code, 0);
    assert!(out.contains("1 slides, 1 media files"), "{out}");
    for file in ["index.html", "viewer.js", "print.html", "media/Data_pic.png"] {
        assert!(out_dir.join(file).is_file(), "{file}");
    }
    let (code, _, err) = kn(&["html", "--slides", "7", key.to_str().unwrap()]);
    assert_eq!(code, 2, "{err}");
    std::fs::remove_dir_all(dir).unwrap();
}

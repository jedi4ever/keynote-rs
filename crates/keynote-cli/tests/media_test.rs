//! `kn media`: list and extract pictures and movies.

use std::process::Command;

use iwork_testkit::zip_package;

const XML: &[u8] = br#"<key:presentation xmlns:key="k" xmlns:sf="s"><key:slide-list>
  <key:slide><key:page><sf:layers><sf:layer><sf:drawables><sf:media><sf:content><sf:image-media>
    <sf:filtered-image><sf:filtered><sf:data sf:path="Data/pic.png"/></sf:filtered></sf:filtered-image>
  </sf:image-media></sf:content></sf:media></sf:drawables></sf:layer></sf:layers></key:page></key:slide>
  <key:slide><key:page><sf:layers><sf:layer><sf:drawables><sf:media><sf:content><sf:image-media>
    <sf:filtered-image><sf:filtered><sf:data sf:path="Data/pic.png"/></sf:filtered></sf:filtered-image>
  </sf:image-media></sf:content></sf:media><sf:media><sf:content><sf:image-media>
    <sf:filtered-image><sf:filtered><sf:data sf:path="Data/other.jpg"/></sf:filtered></sf:filtered-image>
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

/// A two-slide deck (slide 1: pic.png; slide 2: pic.png and other.jpg) in its own folder.
fn deck(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("kn-media-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let entries: [(&str, &[u8]); 3] = [
        ("index.apxl", XML),
        ("Data/pic.png", b"\x89PNG"),
        ("Data/other.jpg", b"\xff\xd8\xff"),
    ];
    std::fs::write(dir.join("talk.key"), zip_package(&entries, false)).unwrap();
    dir
}

#[test]
fn without_a_folder_it_lists_every_picture_with_its_slide() {
    let dir = deck("list");
    let (code, out, err) = kn(&["media", dir.join("talk.key").to_str().unwrap()]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(
        out,
        "1\tpicture\timage/png\t4\tData/pic.png\n\
         2\tpicture\timage/png\t4\tData/pic.png\n\
         2\tpicture\timage/jpeg\t3\tData/other.jpg\n"
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn with_a_folder_it_writes_each_file_once() {
    let dir = deck("extract");
    let out_dir = dir.join("out");
    let key = dir.join("talk.key");
    let (code, out, err) = kn(&["media", "-o", out_dir.to_str().unwrap(), key.to_str().unwrap()]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("2 files"), "{out}");
    assert_eq!(std::fs::read(out_dir.join("pic.png")).unwrap(), b"\x89PNG");
    assert_eq!(std::fs::read(out_dir.join("other.jpg")).unwrap(), b"\xff\xd8\xff");
    assert_eq!(std::fs::read_dir(&out_dir).unwrap().count(), 2);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn slides_narrows_the_selection_and_bad_input_is_a_usage_error() {
    let dir = deck("slides");
    let key = dir.join("talk.key");
    let out_dir = dir.join("one");
    let (code, _, err) = kn(&[
        "media",
        "--slides",
        "1",
        "-o",
        out_dir.to_str().unwrap(),
        key.to_str().unwrap(),
    ]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(std::fs::read_dir(&out_dir).unwrap().count(), 1);
    assert_eq!(kn(&["media", "--slides", "9", key.to_str().unwrap()]).0, 2);
    assert_eq!(kn(&["media", "--nope", key.to_str().unwrap()]).0, 2);
    assert_eq!(kn(&["media"]).0, 2);
    std::fs::remove_dir_all(dir).unwrap();
}

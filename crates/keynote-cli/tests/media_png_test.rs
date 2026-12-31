//! `kn media -o DIR --png`: pictures browsers cannot show are written as PNG (TIFF, and
//! the first page of a PDF, ADR 0028); without `--png` every file is written as stored.

use std::process::Command;

use iwork_testkit::{one_page_pdf, zip_package};

const XML: &[u8] = br#"<key:presentation xmlns:key="k" xmlns:sf="s"><key:slide-list>
  <key:slide><key:page><sf:layers><sf:layer><sf:drawables><sf:media><sf:content><sf:image-media>
    <sf:filtered-image><sf:filtered><sf:data sf:path="Data/art.pdf"/></sf:filtered></sf:filtered-image>
  </sf:image-media></sf:content></sf:media></sf:drawables></sf:layer></sf:layers></key:page></key:slide>
  </key:slide-list></key:presentation>"#;

/// Runs `kn media -o OUT [--png]` on a one-slide deck whose picture is a PDF; returns the
/// PDF and the names and bytes of the files written.
fn extract(name: &str, png: bool) -> (Vec<u8>, Vec<(String, Vec<u8>)>) {
    let dir = std::env::temp_dir().join(format!("kn-media-png-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let pdf = one_page_pdf(40, 20, "0 1 0 rg 0 0 40 20 re f");
    let entries: [(&str, &[u8]); 2] = [("index.apxl", XML), ("Data/art.pdf", &pdf)];
    let key = dir.join("talk.key");
    std::fs::write(&key, zip_package(&entries, false)).unwrap();
    let out_dir = dir.join("out");
    let mut args = vec!["media", "-o", out_dir.to_str().unwrap(), key.to_str().unwrap()];
    if png {
        args.insert(1, "--png");
    }
    let output = Command::new(env!("CARGO_BIN_EXE_kn"))
        .args(&args)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let mut files: Vec<(String, Vec<u8>)> = std::fs::read_dir(&out_dir)
        .unwrap()
        .map(|entry| {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            (name, std::fs::read(&path).unwrap())
        })
        .collect();
    files.sort();
    std::fs::remove_dir_all(dir).unwrap();
    (pdf, files)
}

#[test]
fn with_png_a_pdf_picture_is_written_as_a_png_of_its_page() {
    let (_, files) = extract("convert", true);
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].0, "art.png");
    let png = &files[0].1;
    assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
    // IHDR: twice the page's 40 x 20 points.
    assert_eq!(&png[16..24], &[0, 0, 0, 80, 0, 0, 0, 40]);
}

#[test]
fn without_png_the_pdf_is_written_as_stored() {
    let (pdf, files) = extract("stored", false);
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].0, "art.pdf");
    assert!(files[0].1 == pdf);
}

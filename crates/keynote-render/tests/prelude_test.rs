//! The high-level layer: `use keynote_render::prelude::*` and one call per output.

use iwork_testkit::zip_package;
use keynote_render::prelude::*;

const XML: &[u8] = br#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a"><key:slide-list>
  <key:slide><key:bullets><key:headline key:depth="0"><key:text><sf:text-storage><sf:text-body>
    <sf:layout><sf:p>Hello</sf:p></sf:layout></sf:text-body></sf:text-storage></key:text></key:headline>
  </key:bullets><key:thumbnails><sf:data sf:path="thumb.jpg"/></key:thumbnails></key:slide>
  <key:slide><key:page><sf:layers><sf:layer><sf:drawables><sf:media><sf:content><sf:image-media>
    <sf:filtered-image><sf:filtered><sf:data sf:path="Data/pic 1.png"/></sf:filtered></sf:filtered-image>
  </sf:image-media></sf:content></sf:media></sf:drawables></sf:layer></sf:layers></key:page></key:slide>
  <key:slide/></key:slide-list></key:presentation>"#;

fn deck() -> Presentation {
    let entries: [(&str, &[u8]); 3] = [
        ("index.apxl", XML),
        ("Data/pic 1.png", b"png bytes"),
        ("thumb.jpg", b"jpeg bytes"),
    ];
    open_bytes(zip_package(&entries, false)).unwrap()
}

#[test]
fn markdown_and_html_wrap_the_low_level_functions() {
    let deck = deck();
    let url = |entry: &str| keynote_render::media_path(entry);
    assert_eq!(
        deck.to_markdown(),
        keynote_render::deck_markdown(&deck, "Presentation", &url)
    );
    assert!(deck.to_markdown().contains("![pic 1.png](media/Data_pic_1.png)"));
    assert_eq!(
        deck.to_html(),
        keynote_render::deck_html(&deck, "Presentation", &url)
    );
    let print = deck.to_print_html();
    assert!(
        print.contains("class=\"print\"") && print.contains("id=\"s3\""),
        "{print}"
    );
}

#[test]
fn options_choose_slides_and_title() {
    let deck = deck();
    let html = deck
        .to_html_with(&ExportOptions::default().slides(2..=3).title("Talk"))
        .unwrap();
    assert!(!html.contains("id=\"s1\"") && html.contains("id=\"s3\""));
    assert!(html.contains("<title>Talk</title>"));
    let html = deck.to_html_with(&ExportOptions::default().slides(..2)).unwrap();
    assert!(html.contains("id=\"s1\"") && !html.contains("id=\"s2\""));
    let html = deck
        .to_html_with(&ExportOptions::default().slide_list("1, 3"))
        .unwrap();
    assert!(html.contains("id=\"s3\"") && !html.contains("id=\"s2\""));
    let error = deck
        .to_html_with(&ExportOptions::default().slides(4..))
        .unwrap_err();
    assert!(matches!(error, ExportError::Slides(_)), "{error}");
    assert!(deck
        .to_print_html_with(&ExportOptions::default().slides(9..=9))
        .is_err());
}

#[test]
fn write_html_dir_writes_the_folder_kn_html_writes() {
    let dir = std::env::temp_dir().join(format!("kn-sdk-html-{}", std::process::id()));
    let mut deck = deck();
    let options = ExportOptions::default().print(true).thumbnails(true);
    let folder = deck.write_html_dir_with(&dir, &options).unwrap();
    assert_eq!(folder.index, dir.join("index.html"));
    assert_eq!(
        (folder.slides, folder.media_files),
        (3, 2),
        "the picture and the thumbnail"
    );
    assert_eq!(
        std::fs::read(dir.join("media/Data_pic_1.png")).unwrap(),
        b"png bytes"
    );
    assert_eq!(
        std::fs::read(dir.join("thumbnails/1.jpg")).unwrap(),
        b"jpeg bytes"
    );
    assert!(dir.join("viewer.js").is_file() && dir.join("print.html").is_file());
    let again = deck.write_html_dir(&dir).unwrap();
    assert_eq!(again.media_files, 0, "files already there are kept");
    std::fs::remove_dir_all(dir).unwrap();
}

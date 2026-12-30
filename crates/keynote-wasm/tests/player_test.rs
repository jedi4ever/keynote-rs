//! The player's deck model, natively: info, media entries, page HTML and Markdown of a
//! deck built in memory (never a corpus file).

use iwork_testkit::zip_package;
use keynote_wasm::player_page::PAGE_CSP;
use keynote_wasm::{media_urls, PlayerDeck};

const PICTURE: &[u8] = b"\x89PNG fake picture bytes";

/// Two slides, the first with a picture `pic.png` (stored in the package), 1920 x 1080.
fn deck_bytes() -> Vec<u8> {
    let xml = br#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a" key:version="2004102100">
      <key:size sfa:w="1920" sfa:h="1080"/>
      <key:slide-list><key:slide><key:page><sf:layers><sf:layer><sf:drawables>
        <sf:image><sf:geometry><sf:size sfa:w="50" sfa:h="40"/><sf:position sfa:x="10" sfa:y="20"/></sf:geometry>
          <sf:binary><sf:data sf:path="pic.png"/></sf:binary></sf:image>
      </sf:drawables></sf:layer></sf:layers></key:page></key:slide>
      <key:slide><key:page><sf:layers><sf:layer><sf:drawables/></sf:layer></sf:layers></key:page></key:slide>
      </key:slide-list></key:presentation>"#;
    zip_package(&[("index.apxl", xml), ("pic.png", PICTURE)], false)
}

#[test]
fn info_counts_slides_media_and_size() {
    let deck = PlayerDeck::open(deck_bytes()).unwrap();
    assert_eq!(deck.slide_count(), 2);
    assert_eq!(
        deck.info_json(),
        r#"{"generation":"apxl2","slides":2,"skipped":0,"masters":0,"width":1920,"height":1080,"media":1}"#
    );
}

#[test]
fn hands_out_only_the_media_entries_of_the_slides() {
    let mut deck = PlayerDeck::open(deck_bytes()).unwrap();
    assert_eq!(deck.used_entries(), ["pic.png".to_owned()]);
    assert_eq!(deck.entry_bytes("pic.png").unwrap(), PICTURE);
    assert!(deck
        .entry_bytes("index.apxl")
        .unwrap_err()
        .contains("not a media entry"));
}

#[test]
fn page_has_every_slide_the_viewer_script_and_its_policy() {
    let deck = PlayerDeck::open(deck_bytes()).unwrap();
    let page = deck.page_html("Talk <1>", &["blob:https://player.example/1234".to_owned()]);
    assert_eq!(page.matches("<div class=\"frame").count(), 2);
    assert!(page.contains("src=\"blob:https://player.example/1234\""));
    assert!(page.contains("<script src=\"viewer.js\" defer></script>"));
    assert!(page.contains(PAGE_CSP));
    assert!(page.contains("<title>Talk &lt;1&gt;</title>"));
    assert!(page.contains("data-action=\"present\"") && page.contains("data-action=\"grid\""));
    assert!(!page.contains("data-action=\"export\""));
}

#[test]
fn urls_that_are_not_blob_urls_are_dropped() {
    let deck = PlayerDeck::open(deck_bytes()).unwrap();
    for bad in [
        "javascript:alert(1)",
        "https://tracker.example/p.png",
        "blob:x\" onerror=\"alert(1)",
        "",
    ] {
        let page = deck.slide_html(0, &[bad.to_owned()]);
        assert!(page.contains("src=\"data:,\""), "{bad}: {page}");
        assert!(!page.contains("alert") && !page.contains("tracker"), "{bad}");
    }
    let entries = ["a.png".to_owned(), "b.png".to_owned()];
    let urls = ["blob:null/1".to_owned()];
    assert_eq!(media_urls(&entries, &urls).len(), 1, "missing URLs stay missing");
    assert_eq!(deck.slide_html(9, &[]), "");
}

#[test]
fn markdown_has_a_heading_per_slide() {
    let deck = PlayerDeck::open(deck_bytes()).unwrap();
    let markdown = deck.markdown("Talk");
    assert!(markdown.starts_with("# Talk\n"));
    assert!(markdown.contains("## Slide 1") && markdown.contains("## Slide 2"));
}

#[test]
fn refuses_empty_input_and_files_that_are_not_decks() {
    assert_eq!(PlayerDeck::open(Vec::new()).err().unwrap(), "the file is empty");
    assert!(PlayerDeck::open(b"not a zip".to_vec()).is_err());
    let no_deck = zip_package(&[("readme.txt", b"hello")], false);
    assert!(PlayerDeck::open(no_deck).is_err());
}

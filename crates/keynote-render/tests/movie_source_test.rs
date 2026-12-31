//! A Keynote 2-5 movie whose stored movie only points at the file as inserted plays that
//! file: the page's `<video>` names it and the export carries it.

use iwork_testkit::zip_package;
use keynote::open_bytes;
use keynote_render::PresentationExt as _;

#[test]
fn the_video_plays_the_file_that_holds_the_movie() {
    let xml = br#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a" key:version="2004102100">
      <key:slide-list><key:slide><key:page><sf:layers><sf:layer><sf:drawables>
        <sf:media><sf:geometry><sf:size sfa:w="320" sfa:h="240"/><sf:position sfa:x="10" sfa:y="20"/></sf:geometry>
          <sf:self-contained-movie><sf:other-datas><sf:data sf:path="clip-2.mov"/></sf:other-datas>
            <sf:main-movie sf:path="clip-22.mov"/></sf:self-contained-movie></sf:media>
      </sf:drawables></sf:layer></sf:layers></key:page></key:slide></key:slide-list></key:presentation>"#;
    let files: [(&str, &[u8]); 3] = [
        ("index.apxl", xml),
        ("clip-2.mov", b"data"),
        ("clip-22.mov", b"pointer"),
    ];
    let deck = open_bytes(zip_package(&files, false)).unwrap();
    let html = deck.to_html();
    let video = html
        .split("<video")
        .nth(1)
        .and_then(|rest| rest.split('>').next())
        .unwrap();
    assert!(
        video.contains("clip-2.mov") && !video.contains("clip-22.mov"),
        "{video}"
    );
}

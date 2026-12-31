use iwork_testkit::zip_package;
use keynote::{open_bytes, MediaKind};

/// Keynote 2-4 store a movie or sound as `sf:self-contained-movie`: the file as inserted in
/// `sf:other-datas`, the movie Keynote plays in `sf:main-movie`. A second use of the same
/// media names both by reference: `sf:data-ref` and `sf:main-movie-ref` (corpus: dir 2-4
/// `media.key` slides 6 and 13).
#[test]
fn a_main_movie_reference_names_the_same_movie_as_the_main_movie() {
    let xml = br#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a" key:version="2004102100">
      <key:slide-list>
      <key:slide><key:page><sf:layers><sf:layer><sf:drawables>
        <sf:media><sf:geometry><sf:size sfa:w="53" sfa:h="53"/><sf:position sfa:x="486" sfa:y="358"/></sf:geometry>
          <sf:self-contained-movie><sf:other-datas><sf:data sfa:ID="W" sf:path="sound.wav"/></sf:other-datas>
            <sf:main-movie sfa:ID="M" sf:path="sound-22.mov"/></sf:self-contained-movie></sf:media>
      </sf:drawables></sf:layer></sf:layers></key:page></key:slide>
      <key:slide><key:page><sf:layers><sf:layer><sf:drawables>
        <sf:media><sf:geometry><sf:size sfa:w="53" sfa:h="53"/><sf:position sfa:x="486" sfa:y="358"/></sf:geometry>
          <sf:self-contained-movie><sf:other-datas><sf:data-ref sfa:IDREF="W"/></sf:other-datas>
            <sf:main-movie-ref sfa:IDREF="M"/></sf:self-contained-movie></sf:media>
      </sf:drawables></sf:layer></sf:layers></key:page></key:slide>
      </key:slide-list></key:presentation>"#;
    let deck = open_bytes(zip_package(&[("index.apxl", xml)], false)).unwrap();
    for slide in deck.slides() {
        let media = &slide.media[0];
        assert_eq!(
            (media.kind, media.entry.as_deref()),
            (MediaKind::Movie, Some("sound-22.mov"))
        );
    }
}

/// The main movie of a self-contained movie is a small `QuickTime` reference movie: it
/// points at the file as inserted, named in `sf:other-datas` (corpus: dir 5 `media.key`,
/// whose `sample_iTunes-22.mov` holds only an alias to `sample_iTunes-2.mov`). That file is
/// the one a player can play.
#[test]
fn a_self_contained_movie_names_the_file_that_holds_its_data() {
    let xml = br#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a" key:version="2004102100">
      <key:slide-list>
      <key:slide><key:page><sf:layers><sf:layer><sf:drawables>
        <sf:media><sf:geometry><sf:size sfa:w="53" sfa:h="53"/><sf:position sfa:x="486" sfa:y="358"/></sf:geometry>
          <sf:self-contained-movie><sf:other-datas><sf:data sfa:ID="W" sf:path="clip-2.mov"/></sf:other-datas>
            <sf:main-movie sfa:ID="M" sf:path="clip-22.mov"/></sf:self-contained-movie></sf:media>
        <sf:media><sf:geometry><sf:size sfa:w="53" sfa:h="53"/><sf:position sfa:x="86" sfa:y="358"/></sf:geometry>
          <sf:self-contained-movie><sf:other-datas><sf:data-ref sfa:IDREF="W"/></sf:other-datas>
            <sf:main-movie-ref sfa:IDREF="M"/></sf:self-contained-movie></sf:media>
        <sf:media><sf:geometry><sf:size sfa:w="53" sfa:h="53"/><sf:position sfa:x="6" sfa:y="8"/></sf:geometry>
          <sf:self-contained-movie><sf:main-movie sf:path="alone.mov"/></sf:self-contained-movie></sf:media>
      </sf:drawables></sf:layer></sf:layers></key:page></key:slide>
      </key:slide-list></key:presentation>"#;
    let deck = open_bytes(zip_package(&[("index.apxl", xml)], false)).unwrap();
    let media = &deck.slides()[0].media;
    let sources: Vec<_> = media.iter().map(|m| m.source.as_deref()).collect();
    assert_eq!(sources, [Some("clip-2.mov"), Some("clip-2.mov"), None]);
    assert_eq!(
        media[0].entry.as_deref(),
        Some("clip-22.mov"),
        "the stored movie stays the entry"
    );
    assert_eq!(media[0].playable(), Some("clip-2.mov"));
    assert_eq!(media[2].playable(), Some("alone.mov"));
}

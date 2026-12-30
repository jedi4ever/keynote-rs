use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};
use keynote::{open_bytes, Repeat};

/// A movie header (`moov/mvhd`, version 0) with `scale` units per second.
fn movie(scale: u32) -> Vec<u8> {
    let mut mvhd = Vec::new();
    mvhd.extend_from_slice(&108u32.to_be_bytes());
    mvhd.extend_from_slice(b"mvhd");
    mvhd.extend_from_slice(&[0; 12]); // version, flags, creation and change times
    mvhd.extend_from_slice(&scale.to_be_bytes());
    mvhd.resize(108, 0);
    let mut moov = 116u32.to_be_bytes().to_vec(); // 8 + the 108-byte mvhd
    moov.extend_from_slice(b"moov");
    moov.extend_from_slice(&mvhd);
    moov
}

fn reference(id: u64) -> ProtoWriter {
    let mut r = ProtoWriter::new();
    r.varint(1, id);
    r
}

#[test]
fn keynote_4_5_movie_times_are_in_the_movies_own_units() {
    let xml = br#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a" key:version="92008102400">
      <key:slide-list><key:slide><key:page><sf:layers><sf:layer><sf:drawables>
      <sf:media><sf:geometry><sf:size sfa:w="50" sfa:h="40"/><sf:position sfa:x="10" sfa:y="20"/></sf:geometry>
        <sf:content><sf:movie-media sf:muted="true" sf:volume="0.5" sf:looping="palindrome" sf:start-time="48" sf:end-time="1566">
        <sf:self-contained-movie><sf:main-movie sf:path="clip.mov"/></sf:self-contained-movie></sf:movie-media></sf:content></sf:media>
      </sf:drawables></sf:layer></sf:layers></key:page></key:slide></key:slide-list></key:presentation>"#;
    let clip = movie(600);
    let deck = open_bytes(zip_package(&[("index.apxl", xml), ("clip.mov", &clip)], false)).unwrap();
    let playback = deck.slides()[0].media[0].playback.clone().unwrap();
    let got = (
        playback.start,
        playback.end,
        playback.repeat,
        playback.volume,
        playback.muted,
    );
    assert_eq!(
        got,
        (Some(0.08), Some(2.61), Repeat::BackAndForth, Some(0.5), true)
    );
}

#[test]
fn iwa_movies_keep_start_end_in_seconds_and_repeat() {
    let mut w = IwaWriter::new();
    let mut add = |id: u64, type_id: u32, payload: &ProtoWriter| {
        w.object(&ArchiveSpec {
            identifier: id,
            messages: vec![(type_id, payload.finish())],
            references: vec![],
        });
    };
    add(1, 1, ProtoWriter::new().message(2, &reference(2)));
    add(
        2,
        2,
        ProtoWriter::new().message(3, ProtoWriter::new().message(2, &reference(3))),
    );
    add(3, 4, ProtoWriter::new().message(2, &reference(10)));
    add(10, 5, ProtoWriter::new().message(7, &reference(20)));
    let mut movie = ProtoWriter::new();
    movie
        .fixed32(3, 1.5f32.to_bits())
        .fixed32(4, 7.5f32.to_bits())
        .varint(24, 1);
    add(20, 3007, &movie);
    let deck = open_bytes(zip_package(&[("Index/Document.iwa", &w.finish())], false)).unwrap();
    let playback = deck.slides()[0].media[0].playback.clone().unwrap();
    assert_eq!(
        (playback.start, playback.end, playback.repeat),
        (Some(1.5), Some(7.5), Repeat::Loop)
    );
}

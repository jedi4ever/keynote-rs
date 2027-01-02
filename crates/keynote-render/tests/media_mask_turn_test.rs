//! A turned picture behind a mask: the mask has an angle of its own. Keynote 6+ stores the
//! mask (3006) in the picture's own, unturned space, so a mask kept upright on the slide
//! holds minus the picture's angle; Keynote 2-5 store `sf:crop-geometry` on the slide with
//! its own `sf:angle`. The page turns the visible box by both and the picture back by the
//! mask's.

use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};
use keynote::open_bytes;

fn reference(id: u64) -> ProtoWriter {
    let mut r = ProtoWriter::new();
    r.varint(1, id);
    r
}

fn drawable(at: (f32, f32), size: (f32, f32), angle: f32) -> ProtoWriter {
    let mut position = ProtoWriter::new();
    position.fixed32(1, at.0.to_bits()).fixed32(2, at.1.to_bits());
    let mut extent = ProtoWriter::new();
    extent.fixed32(1, size.0.to_bits()).fixed32(2, size.1.to_bits());
    let mut geometry = ProtoWriter::new();
    geometry.message(1, &position).message(2, &extent);
    geometry.varint(3, 3).fixed32(4, angle.to_bits());
    let mut drawable = ProtoWriter::new();
    drawable.message(1, &geometry);
    drawable
}

/// A 400 x 300 picture at (100, 50) turned 30 degrees, behind a 100 x 300 mask at (50, 0)
/// in the picture's space that is turned back by 30 (stored as 330).
fn iwa_deck() -> keynote::Presentation {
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
    let mut picture = ProtoWriter::new();
    picture
        .message(1, &drawable((100.0, 50.0), (400.0, 300.0), 30.0))
        .message(5, &reference(21))
        .message(11, &reference(129));
    add(20, 3005, &picture);
    add(
        21,
        3006,
        ProtoWriter::new().message(1, &drawable((50.0, 0.0), (100.0, 300.0), 330.0)),
    );
    let mut entry = ProtoWriter::new();
    entry.varint(1, 129).string(3, "pic.jpg").string(4, "pic-129.jpg");
    add(40, 11006, ProtoWriter::new().message(4, &entry));
    let files: [(&str, &[u8]); 2] = [("Index/Document.iwa", &w.finish()), ("Data/pic-129.jpg", b"jpg")];
    open_bytes(zip_package(&files, false)).unwrap()
}

/// The `<div class="media"` element of slide 1: its own tag and its picture's tag.
fn drawn(deck: &keynote::Presentation) -> (String, String) {
    let html = keynote_render::slide_html(deck, 0, &|entry| entry.to_owned());
    let media = html.split("<div class=\"media\"").nth(1).unwrap().to_owned();
    let (outer, rest) = media.split_once('>').unwrap();
    (outer.to_owned(), rest.split('>').next().unwrap().to_owned())
}

fn rounded(frame: Option<keynote::Frame>) -> [i64; 4] {
    let f = frame.unwrap();
    #[allow(clippy::cast_possible_truncation)]
    [f.x, f.y, f.width, f.height].map(|v| v.round() as i64)
}

#[test]
fn a_keynote_6_mask_turned_back_stays_upright_and_the_picture_turns_inside() {
    let deck = iwa_deck();
    let picture = &deck.slides()[0].media[0];
    assert_eq!(
        (picture.rotation.round(), picture.mask_turn.round()),
        (30.0, -30.0)
    );
    // The mask's centre sits 100 left of the picture's centre (300, 200), turned with it.
    assert_eq!(rounded(picture.visible_frame()), [163, 100, 100, 300]);
    let (outer, inner) = drawn(&deck);
    assert!(outer.contains("left:163.39"), "{outer}");
    assert!(outer.contains("top:100"), "{outer}");
    assert!(!outer.contains("rotate("), "{outer}");
    assert!(inner.contains("left:-63.39"), "{inner}");
    assert!(inner.contains("top:-50"), "{inner}");
    assert!(inner.contains("transform:rotate(-30.00deg)"), "{inner}");
}

#[test]
fn a_keynote_2_to_5_position_is_the_top_left_of_the_turned_outline() {
    // An upright strip 20 x 400 at (100, 50), of which the part from y 100 to 300 shows.
    let xml = br#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a" key:version="92008102400">
      <key:slide-list><key:slide><key:page><sf:layers><sf:layer><sf:drawables>
      <sf:media><sf:geometry sf:angle="90"><sf:size sfa:w="400" sfa:h="20"/>
        <sf:position sfa:x="100" sfa:y="50"/></sf:geometry>
        <sf:crop-geometry sf:angle="90"><sf:size sfa:w="200" sfa:h="20"/>
        <sf:position sfa:x="100" sfa:y="100"/></sf:crop-geometry>
        <sf:content><sf:image-media><sf:filtered-image><sf:unfiltered><sf:data sf:path="pic.png"/>
        </sf:unfiltered></sf:filtered-image></sf:image-media></sf:content></sf:media>
      </sf:drawables></sf:layer></sf:layers></key:page></key:slide></key:slide-list></key:presentation>"#;
    let deck = open_bytes(zip_package(&[("index.apxl", xml)], false)).unwrap();
    let picture = &deck.slides()[0].media[0];
    assert_eq!((picture.rotation.round(), picture.mask_turn.round()), (90.0, 0.0));
    // Unturned frames about the real centres: the picture's (110, 250), the mask's (110, 200).
    assert_eq!(rounded(picture.frame), [-90, 240, 400, 20]);
    assert_eq!(rounded(picture.visible_frame()), [10, 190, 200, 20]);
    let (outer, inner) = drawn(&deck);
    assert!(outer.contains("transform:rotate(-90.00deg)"), "{outer}");
    // In the turned box the picture runs 150 past the mask's start and 50 past its end.
    assert!(inner.contains("left:-150"), "{inner}");
    assert!(inner.contains("top:0"), "{inner}");
    assert!(!inner.contains("rotate("), "{inner}");
}

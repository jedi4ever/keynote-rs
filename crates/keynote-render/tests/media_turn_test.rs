//! Pictures and movies are drawn flipped and turned as stored: Keynote 6+ keeps both in the
//! drawable's geometry (flags with 4 = flipped horizontally, angle in degrees), Keynote 2-5
//! in `sf:geometry` (`sf:horizontalFlip`, `sf:verticalFlip`, `sf:angle`).

use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};
use keynote::open_bytes;

fn reference(id: u64) -> ProtoWriter {
    let mut r = ProtoWriter::new();
    r.varint(1, id);
    r
}

/// A drawable 400 x 300 at (100, 50) with geometry `flags` and `angle`.
fn drawable(flags: u64, angle: f32) -> ProtoWriter {
    let mut position = ProtoWriter::new();
    position.fixed32(1, 100f32.to_bits()).fixed32(2, 50f32.to_bits());
    let mut size = ProtoWriter::new();
    size.fixed32(1, 400f32.to_bits()).fixed32(2, 300f32.to_bits());
    let mut geometry = ProtoWriter::new();
    geometry.message(1, &position).message(2, &size);
    geometry.varint(3, flags).fixed32(4, angle.to_bits());
    let mut drawable = ProtoWriter::new();
    drawable.message(1, &geometry);
    drawable
}

/// A Keynote 6+ deck with three pictures: as stored by default (flags 3), flipped (flags
/// 7), and turned upside down (angle 180).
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
    let mut slide = ProtoWriter::new();
    for (id, flags, angle) in [(20, 3, 0.0), (21, 7, 0.0), (22, 3, 180.0)] {
        slide.message(7, &reference(id));
        let mut picture = ProtoWriter::new();
        picture
            .message(1, &drawable(flags, angle))
            .message(11, &reference(129));
        add(id, 3005, &picture);
    }
    add(10, 5, &slide);
    let mut entry = ProtoWriter::new();
    entry.varint(1, 129).string(3, "pic.jpg").string(4, "pic-129.jpg");
    add(40, 11006, ProtoWriter::new().message(4, &entry));
    let files: [(&str, &[u8]); 2] = [("Index/Document.iwa", &w.finish()), ("Data/pic-129.jpg", b"jpg")];
    open_bytes(zip_package(&files, false)).unwrap()
}

/// The `<div class="media"` elements of slide 1, each up to its closing tag.
fn media_elements(deck: &keynote::Presentation) -> Vec<String> {
    let html = keynote_render::slide_html(deck, 0, &|entry| entry.to_owned());
    html.split("<div class=\"media\"")
        .skip(1)
        .map(|m| m.split("</div>").next().unwrap_or("").to_owned())
        .collect()
}

#[test]
fn a_flipped_picture_is_mirrored_and_a_turned_one_turned() {
    let deck = iwa_deck();
    let media = &deck.slides()[0].media;
    let stored: Vec<_> = media.iter().map(|m| (m.flip, m.rotation.round())).collect();
    assert_eq!(
        stored,
        [
            ((false, false), 0.0),
            ((true, false), 0.0),
            ((false, false), 180.0)
        ]
    );
    let drawn = media_elements(&deck);
    assert!(!drawn[0].contains("transform"), "{}", drawn[0]);
    assert!(drawn[1].contains("transform:scale(-1,1)"), "{}", drawn[1]);
    assert!(!drawn[1].contains("rotate("), "{}", drawn[1]);
    // Keynote's angle is counter-clockwise, CSS's clockwise.
    assert!(drawn[2].contains("transform:rotate(-180.00deg)"), "{}", drawn[2]);
}

#[test]
fn keynote_2_to_5_pictures_keep_their_flip_and_angle() {
    let xml = br#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a" key:version="92008102400">
      <key:slide-list><key:slide><key:page><sf:layers><sf:layer><sf:drawables>
      <sf:media><sf:geometry sf:angle="30" sf:verticalFlip="true"><sf:size sfa:w="200" sfa:h="100"/>
        <sf:position sfa:x="10" sfa:y="20"/></sf:geometry>
        <sf:content><sf:image-media><sf:filtered-image><sf:unfiltered><sf:data sf:path="pic.png"/>
        </sf:unfiltered></sf:filtered-image></sf:image-media></sf:content></sf:media>
      </sf:drawables></sf:layer></sf:layers></key:page></key:slide></key:slide-list></key:presentation>"#;
    let deck = open_bytes(zip_package(&[("index.apxl", xml)], false)).unwrap();
    let picture = &deck.slides()[0].media[0];
    assert_eq!((picture.flip, picture.rotation.round()), ((false, true), 30.0));
    let drawn = media_elements(&deck);
    assert!(drawn[0].contains("transform:rotate(-30.00deg)"), "{}", drawn[0]);
    assert!(drawn[0].contains("transform:scale(1,-1)"), "{}", drawn[0]);
}

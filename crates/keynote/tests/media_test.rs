use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};
use keynote::{open_bytes, Frame, MediaKind};

#[allow(clippy::unnecessary_wraps)] // compared with `Option<Frame>` fields
fn frame(x: f64, y: f64, width: f64, height: f64) -> Option<Frame> {
    Some(Frame { x, y, width, height })
}

#[test]
fn keynote_4_5_media_keep_crop_adjusted_data_movies_and_group_offsets() {
    let xml = br#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a" key:version="92008102400">
      <sf:data sfa:ID="D1" sf:path="original.png"/>
      <key:slide-list><key:slide><key:page><sf:layers><sf:layer><sf:drawables>
      <sf:media><sf:geometry><sf:size sfa:w="175" sfa:h="175"/><sf:position sfa:x="475" sfa:y="397"/></sf:geometry>
        <sf:crop-geometry><sf:size sfa:w="100" sfa:h="100"/><sf:position sfa:x="512.5" sfa:y="384.5"/></sf:crop-geometry>
        <sf:content><sf:image-media><sf:filtered-image><sf:unfiltered-ref sfa:IDREF="X"/>
          <sf:filtered><sf:data sf:path="adjusted.png"/></sf:filtered></sf:filtered-image></sf:image-media></sf:content></sf:media>
      <sf:group><sf:geometry><sf:size sfa:w="200" sfa:h="200"/><sf:position sfa:x="400" sfa:y="300"/></sf:geometry>
        <sf:media><sf:geometry><sf:size sfa:w="50" sfa:h="40"/><sf:position sfa:x="10" sfa:y="20"/></sf:geometry>
          <sf:content><sf:movie-media><sf:self-contained-movie><sf:main-movie sf:path="clip.mov"/></sf:self-contained-movie>
          <sf:poster-image><sf:data-ref sfa:IDREF="D1"/></sf:poster-image></sf:movie-media></sf:content></sf:media></sf:group>
      </sf:drawables></sf:layer></sf:layers></key:page></key:slide></key:slide-list></key:presentation>"#;
    let deck = open_bytes(zip_package(&[("index.apxl", xml)], false)).unwrap();
    let media = &deck.slides()[0].media;
    assert_eq!(media.len(), 2);
    assert_eq!(
        (media[0].kind, media[0].entry.as_deref()),
        (MediaKind::Image, Some("adjusted.png"))
    );
    assert_eq!(media[0].frame, frame(475.0, 397.0, 175.0, 175.0));
    assert_eq!(media[0].visible_frame(), frame(512.5, 384.5, 100.0, 100.0));
    assert_eq!(
        (
            media[1].kind,
            media[1].entry.as_deref(),
            media[1].poster.as_deref()
        ),
        (MediaKind::Movie, Some("clip.mov"), Some("original.png"))
    );
    assert_eq!(media[1].frame, frame(410.0, 320.0, 50.0, 40.0));
}

#[test]
fn keynote_2_group_children_are_in_slide_coordinates() {
    let xml = br#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a" key:version="2004102100">
      <key:slide-list><key:slide><key:page><sf:layers><sf:layer><sf:drawables>
      <sf:group><sf:geometry><sf:size sfa:w="200" sfa:h="200"/><sf:position sfa:x="400" sfa:y="300"/></sf:geometry>
        <sf:image><sf:geometry><sf:size sfa:w="50" sfa:h="40"/><sf:position sfa:x="410" sfa:y="320"/></sf:geometry>
          <sf:binary><sf:data sf:path="pic.jpg"/></sf:binary></sf:image></sf:group>
      </sf:drawables></sf:layer></sf:layers></key:page></key:slide></key:slide-list></key:presentation>"#;
    let deck = open_bytes(zip_package(&[("index.apxl", xml)], false)).unwrap();
    assert_eq!(deck.slides()[0].media[0].frame, frame(410.0, 320.0, 50.0, 40.0));
}

fn reference(id: u64) -> ProtoWriter {
    let mut r = ProtoWriter::new();
    r.varint(1, id);
    r
}

fn drawable(x: f32, y: f32, width: f32, height: f32) -> ProtoWriter {
    let mut position = ProtoWriter::new();
    position.fixed32(1, x.to_bits()).fixed32(2, y.to_bits());
    let mut size = ProtoWriter::new();
    size.fixed32(1, width.to_bits()).fixed32(2, height.to_bits());
    let mut geometry = ProtoWriter::new();
    geometry.message(1, &position).message(2, &size);
    let mut drawable = ProtoWriter::new();
    drawable.message(1, &geometry);
    drawable
}

#[test]
fn iwa_images_resolve_data_through_metadata_and_keep_their_mask() {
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
    // The slide node's field 16 is the slide's thumbnail (data id 132).
    add(
        3,
        4,
        ProtoWriter::new()
            .message(2, &reference(10))
            .message(16, &reference(132)),
    );
    add(
        10,
        5,
        ProtoWriter::new()
            .message(7, &reference(20))
            .message(7, &reference(30))
            .message(7, &reference(22)),
    );
    // Picture: data id 129 in field 11, mask 21 at (37.5, -12.5) relative to the picture.
    add(
        20,
        3005,
        ProtoWriter::new()
            .message(1, &drawable(475.0, 397.0, 175.0, 175.0))
            .message(5, &reference(21))
            .message(11, &reference(129)),
    );
    add(
        21,
        3006,
        ProtoWriter::new().message(1, &drawable(37.5, -12.5, 100.0, 100.0)),
    );
    // A picture with image adjustments (field 14): the adjusted picture is data 133 in
    // field 15, which is what Keynote shows; field 11 keeps the original.
    add(
        22,
        3005,
        ProtoWriter::new()
            .message(1, &drawable(0.0, 0.0, 10.0, 10.0))
            .message(11, &reference(129))
            .message(15, &reference(133)),
    );
    // Movie: poster data 130 in field 15, movie data 131 in field 14.
    add(
        30,
        3007,
        ProtoWriter::new()
            .message(1, &drawable(10.0, 20.0, 320.0, 240.0))
            .message(14, &reference(131))
            .message(15, &reference(130)),
    );
    let mut metadata = ProtoWriter::new();
    for (id, name, stored) in [
        (129, "pic.jpg", "pic-129.jpg"),
        (130, "poster.png", "poster-130.png"),
        (131, "clip.mov", "clip-131.mov"),
        (132, "st-a.jpg", "st-a-132.jpg"),
        (133, "pic-adjusted.jpg", "pic-adjusted-133.jpg"),
    ] {
        let mut entry = ProtoWriter::new();
        entry.varint(1, id).string(3, name).string(4, stored);
        metadata.message(4, &entry);
    }
    add(40, 11006, &metadata);
    let package = zip_package(
        &[
            ("Index/Document.iwa", &w.finish()),
            ("Data/pic-129.jpg", b"jpg"),
            ("Data/poster-130.png", b"png"),
            ("Data/clip-131.mov", b"mov"),
            ("Data/st-a-132.jpg", b"thumb"),
            ("Data/pic-adjusted-133.jpg", b"adjusted"),
        ],
        false,
    );
    let deck = open_bytes(package).unwrap();
    let media = &deck.slides()[0].media;
    assert_eq!(media[0].entry.as_deref(), Some("Data/pic-129.jpg"));
    assert_eq!(media[0].visible_frame(), frame(512.5, 384.5, 100.0, 100.0));
    assert_eq!(
        (media[1].kind, media[1].poster.as_deref()),
        (MediaKind::Movie, Some("Data/poster-130.png"))
    );
    assert_eq!(media[1].entry.as_deref(), Some("Data/clip-131.mov"));
    assert_eq!(media[2].entry.as_deref(), Some("Data/pic-adjusted-133.jpg"));
    assert_eq!(deck.slides()[0].thumbnail.as_deref(), Some("Data/st-a-132.jpg"));
}

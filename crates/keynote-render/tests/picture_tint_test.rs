//! A picture fill may carry a tint: a colour laid over the picture at its alpha (Keynote
//! 6+ image fill field 3). Keynote shows a photo under 50% white as a washed-out photo.

use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};
use keynote::{open_bytes, Fill};

fn reference(id: u64) -> ProtoWriter {
    let mut r = ProtoWriter::new();
    r.varint(1, id);
    r
}

/// A deck whose slide background is the stored picture `photo.png`, tinted when `tint`.
fn deck(tint: bool) -> keynote::Presentation {
    let mut w = IwaWriter::new();
    let mut add = |id: u64, type_id: u32, payload: &ProtoWriter| {
        w.object(&ArchiveSpec {
            identifier: id,
            messages: vec![(type_id, payload.finish())],
            references: vec![],
        });
    };
    add(1, 1, ProtoWriter::new().message(2, &reference(2)));
    let mut tree = ProtoWriter::new();
    tree.message(2, &reference(3));
    add(2, 2, ProtoWriter::new().message(3, &tree));
    add(3, 4, ProtoWriter::new().message(2, &reference(10)));
    // Slide style: properties (11) -> fill (1) -> image (3): 2 scaling, 3 tint, 6 data.
    let mut image = ProtoWriter::new();
    image.varint(2, 1);
    if tint {
        let mut white = ProtoWriter::new();
        white.varint(1, 1);
        for field in 3..=5 {
            white.fixed32(field, 1f32.to_bits());
        }
        white.fixed32(6, 0.5f32.to_bits());
        image.message(3, &white);
    }
    image.message(6, &reference(40));
    let mut fill = ProtoWriter::new();
    fill.message(3, &image);
    let mut properties = ProtoWriter::new();
    properties.message(1, &fill);
    add(20, 9, ProtoWriter::new().message(11, &properties));
    add(10, 5, ProtoWriter::new().message(1, &reference(20)));
    let mut record = ProtoWriter::new();
    record
        .varint(1, 40)
        .string(3, "photo.png")
        .string(4, "photo-40.png");
    add(50, 11006, ProtoWriter::new().message(4, &record));
    let files: [(&str, &[u8]); 2] = [("Index/Document.iwa", &w.finish()), ("Data/photo-40.png", b"png")];
    open_bytes(zip_package(&files, false)).unwrap()
}

#[test]
fn a_tinted_picture_fill_is_drawn_under_its_tint() {
    let tinted = deck(true);
    let Some(Fill::Image { tint: Some(tint), .. }) = &tinted.slides()[0].background else {
        panic!("{:?}", tinted.slides()[0].background);
    };
    assert!((tint.alpha - 0.5).abs() < 1e-6 && (tint.red - 1.0).abs() < 1e-6);
    let html = keynote_render::slide_html(&tinted, 0, &|entry| entry.to_owned());
    let layers = "background:linear-gradient(rgba(255,255,255,0.5),rgba(255,255,255,0.5)),url(";
    assert!(html.contains(layers), "{html}");

    let plain = deck(false);
    assert!(matches!(
        &plain.slides()[0].background,
        Some(Fill::Image { tint: None, .. })
    ));
    let html = keynote_render::slide_html(&plain, 0, &|entry| entry.to_owned());
    assert!(
        html.contains("background:url(") && !html.contains("linear-gradient"),
        "{html}"
    );
}

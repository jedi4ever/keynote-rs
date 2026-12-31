//! Instant Alpha: a picture's outline path (image field 10, in the picture's own pixels) is
//! what stays visible; the rest of the picture is cut away.

use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};
use keynote::{open_bytes, PathOp};
use keynote_render::PresentationExt as _;

fn reference(id: u64) -> ProtoWriter {
    let mut w = ProtoWriter::new();
    w.varint(1, id);
    w
}

fn pair(a: f32, b: f32) -> ProtoWriter {
    let mut w = ProtoWriter::new();
    w.fixed32(1, a.to_bits()).fixed32(2, b.to_bits());
    w
}

fn element(kind: u64, points: &[(f32, f32)]) -> ProtoWriter {
    let mut w = ProtoWriter::new();
    w.varint(1, kind);
    for (x, y) in points {
        w.message(2, &pair(*x, *y));
    }
    w
}

#[test]
fn the_outline_path_is_scaled_to_the_frame_and_clips_the_picture() {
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
    slide.message(7, &reference(20)).message(7, &reference(30));
    add(10, 5, &slide);
    let mut geometry = ProtoWriter::new();
    geometry
        .message(1, &pair(10.0, 20.0))
        .message(2, &pair(100.0, 50.0));
    let mut outline = ProtoWriter::new();
    outline
        .message(1, &element(1, &[(0.0, 0.0)]))
        .message(1, &element(2, &[(200.0, 0.0)]))
        .message(1, &element(2, &[(200.0, 100.0)]))
        .message(1, &element(5, &[]));
    // Picture 100 x 50 on the slide, 200 x 100 pixels (field 9), outline in pixels (field 10).
    let mut picture = ProtoWriter::new();
    picture
        .message(1, ProtoWriter::new().message(1, &geometry))
        .message(9, &pair(200.0, 100.0))
        .message(10, &outline)
        .message(11, &reference(129));
    add(20, 3005, &picture);
    let mut movie = ProtoWriter::new();
    movie
        .message(1, ProtoWriter::new().message(1, &geometry))
        .message(14, &reference(131));
    add(30, 3007, &movie);
    let mut entry = ProtoWriter::new();
    entry.varint(1, 129).string(3, "pic.png").string(4, "pic-129.png");
    let mut clip = ProtoWriter::new();
    clip.varint(1, 131)
        .string(3, "clip.mov")
        .string(4, "clip-131.mov");
    add(40, 11006, ProtoWriter::new().message(4, &entry).message(4, &clip));
    let files = [
        ("Index/Document.iwa", w.finish()),
        ("Data/pic-129.png", b"png".to_vec()),
        ("Data/clip-131.mov", b"mov".to_vec()),
    ];
    let files: Vec<(&str, &[u8])> = files.iter().map(|(n, b)| (*n, b.as_slice())).collect();
    let deck = open_bytes(zip_package(&files, false)).unwrap();

    let cutout = deck.slides()[0].media[0].cutout.clone().unwrap();
    let expected = [
        PathOp::Move(0.0, 0.0),
        PathOp::Line(100.0, 0.0),
        PathOp::Line(100.0, 50.0),
        PathOp::Close,
    ];
    assert_eq!(cutout, expected);

    let html = keynote_render::slide_html(&deck, 0, &|entry| entry.to_owned());
    let clip = "clip-path:path(evenodd,'M0.00 0.00L100.00 0.00L100.00 50.00Z')";
    assert!(html.contains(clip), "{html}");

    // Movies keep the browser's controls on screen and lose them in print.
    assert!(html.contains("<video controls "), "{html}");
    let print = deck.to_print_html();
    assert!(
        print.contains("<video preload") && !print.contains("<video controls"),
        "{print}"
    );
}

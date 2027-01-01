//! Accessibility descriptions become `alt` / `aria-label`; reflections are drawn below the
//! picture or shape, fading out downwards (ADR 0041).

use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};
use keynote::open_bytes;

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

fn drawable(description: &str) -> ProtoWriter {
    let mut geometry = ProtoWriter::new();
    geometry
        .message(1, &pair(10.0, 20.0))
        .message(2, &pair(100.0, 50.0));
    let mut d = ProtoWriter::new();
    d.message(1, &geometry).string(8, description);
    d
}

fn reflection(opacity: f32) -> ProtoWriter {
    let mut r = ProtoWriter::new();
    r.fixed32(1, opacity.to_bits());
    r
}

fn deck() -> keynote::Presentation {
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
    for id in [20, 21, 22] {
        slide.message(7, &reference(id));
    }
    add(10, 5, &slide);
    let mut picture = ProtoWriter::new();
    picture
        .message(1, &drawable("Avocados & \"limes\""))
        .message(3, &reference(60))
        .message(11, &reference(129));
    add(20, 3005, &picture);
    let mut movie = ProtoWriter::new();
    movie.message(1, &drawable("A wave")).message(14, &reference(131));
    add(21, 3007, &movie);
    let mut inner = ProtoWriter::new();
    inner.message(1, &drawable("Red box")).message(2, &reference(40));
    add(22, 2011, ProtoWriter::new().message(1, &inner));
    let mut color = ProtoWriter::new();
    color.varint(1, 1);
    for (field, value) in (3..).zip([1.0_f32, 0.0, 0.0, 1.0]) {
        color.fixed32(field, value.to_bits());
    }
    let mut props = ProtoWriter::new();
    props
        .message(1, ProtoWriter::new().message(1, &color))
        .message(5, &reflection(0.25));
    add(
        40,
        2025,
        ProtoWriter::new().message(1, ProtoWriter::new().message(11, &props)),
    );
    add(
        60,
        3016,
        ProtoWriter::new().message(11, ProtoWriter::new().message(4, &reflection(0.5))),
    );
    let mut entry = ProtoWriter::new();
    entry.varint(1, 129).string(3, "pic.png").string(4, "pic-129.png");
    let mut clip = ProtoWriter::new();
    clip.varint(1, 131)
        .string(3, "clip.mov")
        .string(4, "clip-131.mov");
    add(50, 11006, ProtoWriter::new().message(4, &entry).message(4, &clip));
    let iwa = w.finish();
    let files: [(&str, &[u8]); 3] = [
        ("Index/Document.iwa", &iwa),
        ("Data/pic-129.png", b"png"),
        ("Data/clip-131.mov", b"mov"),
    ];
    open_bytes(zip_package(&files, false)).unwrap()
}

fn html() -> String {
    keynote_render::slide_html(&deck(), 0, &|entry| entry.to_owned())
}

/// A printed page shows a movie as its still, without the browser's player controls,
/// also when the movie has a description (Keynote's thumbnails show the still).
#[test]
fn a_described_movie_has_no_controls_in_print() {
    let print = keynote_render::print_html(&deck(), "t", &[0], &|entry| entry.to_owned(), None);
    assert!(print.contains("<video aria-label=\"A wave\" preload"), "{print}");
    assert!(!print.contains("controls"), "{print}");
}

#[test]
fn descriptions_become_alt_text_and_labels() {
    let html = html();
    assert!(
        html.contains("alt=\"Avocados &amp; &quot;limes&quot;\""),
        "{html}"
    );
    assert!(html.contains("<video aria-label=\"A wave\" "), "{html}");
    assert!(html.contains("role=\"img\" aria-label=\"Red box\""), "{html}");
}

#[test]
fn reflections_mirror_the_object_below_it_with_a_fade() {
    let html = html();
    let picture = "-webkit-box-reflect:below 0.00px linear-gradient(transparent ";
    assert!(html.contains(picture), "{html}");
    assert!(html.contains("rgba(0,0,0,0.500) 100.0%)"), "{html}");
    // The shape's canvas reaches below its frame by the padding: the mirror line is moved
    // up to the frame's bottom edge.
    assert!(html.contains("-webkit-box-reflect:below -"), "{html}");
    assert!(html.contains("rgba(0,0,0,0.250) "), "{html}");
}

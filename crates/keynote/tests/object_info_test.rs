//! Keynote 6+ object facts beside the paint: the accessibility description (drawable field
//! 8), locking (drawable field 5) and reflections (media style 11 -> 4, shape style
//! graphic properties 11 -> 5, `{1: opacity}`; an empty message is no reflection).

use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};
use keynote::{open_bytes, Presentation};

fn reference(id: u64) -> ProtoWriter {
    let mut r = ProtoWriter::new();
    r.varint(1, id);
    r
}

fn pair(a: f32, b: f32) -> ProtoWriter {
    let mut w = ProtoWriter::new();
    w.fixed32(1, a.to_bits()).fixed32(2, b.to_bits());
    w
}

/// A drawable at (10, 20) of 100 x 50, with a description and the locked flag when given.
fn drawable(description: Option<&str>, locked: bool) -> ProtoWriter {
    let mut geometry = ProtoWriter::new();
    geometry
        .message(1, &pair(10.0, 20.0))
        .message(2, &pair(100.0, 50.0));
    let mut d = ProtoWriter::new();
    d.message(1, &geometry).varint(5, u64::from(locked));
    if let Some(text) = description {
        d.string(8, text);
    }
    d
}

fn reflection(opacity: Option<f32>) -> ProtoWriter {
    let mut r = ProtoWriter::new();
    if let Some(o) = opacity {
        r.fixed32(1, o.to_bits());
    }
    r
}

/// One slide with a picture (style 60), a movie (style 61) and a shape (style 40, red),
/// then a second picture whose style 62 stores an empty reflection over parent style 60.
fn deck() -> Presentation {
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
    for id in [20, 21, 22, 23] {
        slide.message(7, &reference(id));
    }
    add(10, 5, &slide);
    let mut picture = ProtoWriter::new();
    picture
        .message(1, &drawable(Some("Avocados and limes"), true))
        .message(3, &reference(60));
    add(20, 3005, &picture);
    let mut movie = ProtoWriter::new();
    movie
        .message(1, &drawable(Some("A wave"), false))
        .message(19, &reference(61));
    add(21, 3007, &movie);
    let mut inner = ProtoWriter::new();
    inner
        .message(1, &drawable(Some("Red box"), false))
        .message(2, &reference(40));
    add(22, 2011, ProtoWriter::new().message(1, &inner));
    let mut plain = ProtoWriter::new();
    plain
        .message(1, &drawable(None, false))
        .message(3, &reference(62));
    add(23, 3005, &plain);
    let mut color = ProtoWriter::new();
    color.varint(1, 1);
    for (field, value) in (3..).zip([1.0_f32, 0.0, 0.0, 1.0]) {
        color.fixed32(field, value.to_bits());
    }
    let mut props = ProtoWriter::new();
    props
        .message(1, ProtoWriter::new().message(1, &color))
        .message(5, &reflection(Some(0.3)));
    add(
        40,
        2025,
        ProtoWriter::new().message(1, ProtoWriter::new().message(11, &props)),
    );
    let style = |r: Option<f32>| {
        let mut s = ProtoWriter::new();
        s.message(11, ProtoWriter::new().message(4, &reflection(r)));
        s
    };
    add(60, 3016, &style(Some(0.5)));
    add(61, 3016, &style(Some(0.25)));
    let mut child = style(None);
    child.message(1, ProtoWriter::new().message(3, &reference(60)));
    add(62, 3016, &child);
    open_bytes(zip_package(&[("Index/Document.iwa", &w.finish())], false)).unwrap()
}

#[test]
fn iwa_pictures_movies_and_shapes_keep_their_accessibility_description() {
    let deck = deck();
    let slide = &deck.slides()[0];
    let described: Vec<Option<&str>> = slide
        .media
        .iter()
        .map(|m| m.info.description.as_deref())
        .collect();
    assert_eq!(described, vec![Some("Avocados and limes"), Some("A wave"), None]);
    assert_eq!(slide.shapes[0].info.description.as_deref(), Some("Red box"));
}

#[test]
fn iwa_drawable_field_5_locks_the_object() {
    let deck = deck();
    let slide = &deck.slides()[0];
    let locked: Vec<bool> = slide.media.iter().map(|m| m.info.locked).collect();
    assert_eq!(locked, vec![true, false, false]);
    assert!(!slide.shapes[0].info.locked);
}

#[test]
fn iwa_reflections_come_from_the_media_and_shape_styles() {
    let deck = deck();
    let slide = &deck.slides()[0];
    let opacity: Vec<Option<String>> = slide
        .media
        .iter()
        .map(|m| m.reflection.as_ref().map(|r| format!("{:.2}", r.opacity)))
        .collect();
    let expected = [Some("0.50"), Some("0.25"), None].map(|o| o.map(str::to_owned));
    assert_eq!(
        opacity, expected,
        "an empty reflection message hides the parent's"
    );
    let shape = slide.shapes[0].reflection.as_ref().unwrap();
    assert!((shape.opacity - 0.3).abs() < 1e-6, "{shape:?}");
}

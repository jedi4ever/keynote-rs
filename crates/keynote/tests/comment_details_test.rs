//! Comment details (ADR 0043): where a comment sits, its time, colour and what it is
//! attached to, in Keynote 6+ (free notes 2014, object comments at drawable field 6, text
//! highlights in storage field 23) and Keynote 3-5 (sticky-note geometry and fill).

use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};
use keynote::{open_bytes, Comment, CommentAnchor, Frame, Layer};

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

/// `{1: {1: drawable {1: geometry, 6: comment}}, 2: storage}`: a text shape's part as
/// placeholders, comments and text shapes store it.
fn text_shape(x: f32, y: f32, w: f32, h: f32, storage: u64, comment: Option<u64>) -> ProtoWriter {
    let mut geometry = ProtoWriter::new();
    geometry.message(1, &pair(x, y)).message(2, &pair(w, h));
    let mut drawable = ProtoWriter::new();
    drawable.message(1, &geometry);
    if let Some(id) = comment {
        drawable.message(6, &reference(id));
    }
    let mut base = ProtoWriter::new();
    base.message(1, &drawable);
    let mut shape = ProtoWriter::new();
    shape.message(1, &base).message(2, &reference(storage));
    shape
}

/// Comment info 3056: `{1: text, 2: {1: date (double)}, 3: author}`.
fn info(text: &str, date: f64, author: u64) -> ProtoWriter {
    let mut stamp = ProtoWriter::new();
    stamp.fixed64(1, date.to_bits());
    let mut info = ProtoWriter::new();
    info.string(1, text)
        .message(2, &stamp)
        .message(3, &reference(author));
    info
}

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
    slide.message(7, &reference(20)).message(7, &reference(30));
    add(10, 5, &slide);
    // A free note at (370, 321), 270 x 110, written 2013-10-31 13:31:14 UTC.
    let note = text_shape(370.0, 321.0, 270.0, 110.0, 21, None);
    add(
        20,
        2014,
        ProtoWriter::new().message(1, &note).message(2, &reference(22)),
    );
    add(21, 2001, ProtoWriter::new().string(3, "a simple comment"));
    add(22, 3056, &info("", 404_919_074.1, 23));
    let mut colour = ProtoWriter::new();
    colour.varint(1, 1);
    for (field, value) in [(3, 0.75_f32), (4, 0.94), (5, 0.3), (6, 1.0)] {
        colour.fixed32(field, value.to_bits());
    }
    add(23, 212, ProtoWriter::new().string(1, "Ada").message(2, &colour));
    // A text box with a comment on the object and one on the word "Title".
    let shape = text_shape(100.0, 254.0, 824.0, 260.0, 31, Some(32));
    add(30, 2011, &shape);
    let mut ranges = ProtoWriter::new();
    let mut start = ProtoWriter::new();
    start.varint(1, 0).message(2, &reference(33));
    let mut end = ProtoWriter::new();
    end.varint(1, 5);
    ranges.message(1, &start).message(1, &end);
    let mut storage = ProtoWriter::new();
    storage.string(3, "Title text\n").message(23, &ranges);
    add(31, 2001, &storage);
    add(32, 3056, &info("Comment for a text frame", 404_919_212.4, 23));
    add(33, 2013, ProtoWriter::new().message(1, &reference(34)));
    add(34, 3056, &info("Shorter\nplease", 404_919_300.0, 23));
    open_bytes(zip_package(&[("Index/Document.iwa", &w.finish())], false)).unwrap()
}

#[test]
fn iwa_notes_carry_frame_time_and_author_colour() {
    let deck = iwa_deck();
    let note = &deck.slides()[0].comments[0];
    assert_eq!(note.paragraphs, vec!["a simple comment".to_owned()]);
    assert_eq!(note.author.as_deref(), Some("Ada"));
    assert_eq!(note.anchor, CommentAnchor::Note);
    let frame = Frame {
        x: 370.0,
        y: 321.0,
        width: 270.0,
        height: 110.0,
    };
    assert_eq!(note.frame, Some(frame));
    assert_eq!(note.date_text().as_deref(), Some("2013-10-31 13:31 UTC"));
    let colour = note.color.expect("author colour");
    assert_eq!(
        format!("{:.2} {:.2} {:.2}", colour.red, colour.green, colour.blue),
        "0.75 0.94 0.30"
    );
}

#[test]
fn iwa_comments_on_objects_and_highlights_sit_on_their_object() {
    let deck = iwa_deck();
    let slide = &deck.slides()[0];
    assert_eq!(slide.comments.len(), 3, "{:?}", slide.comments);
    let object: &Comment = &slide.comments[1];
    let frame = Some(Frame {
        x: 100.0,
        y: 254.0,
        width: 824.0,
        height: 260.0,
    });
    assert_eq!(object.paragraphs, vec!["Comment for a text frame".to_owned()]);
    // The text box draws an (unpainted) shape first, then its text.
    assert_eq!(object.anchor, CommentAnchor::Object(Some(Layer::Shape(0))));
    assert_eq!(object.frame, frame);
    assert_eq!(object.author.as_deref(), Some("Ada"));
    assert_eq!(object.date_text().as_deref(), Some("2013-10-31 13:33 UTC"));
    let highlight = &slide.comments[2];
    assert_eq!(
        highlight.paragraphs,
        vec!["Shorter".to_owned(), "please".to_owned()]
    );
    let quote = "Title".to_owned();
    assert_eq!(
        highlight.anchor,
        CommentAnchor::Text {
            layer: Some(Layer::Text(0)),
            quote
        }
    );
    assert_eq!(highlight.frame, frame);
    assert_eq!(
        slide.text[0].paragraphs,
        vec!["Title text".to_owned()],
        "text unchanged"
    );
}

#[test]
fn xml_sticky_notes_carry_their_frame_and_fill() {
    let xml = r#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a" key:version="92008102400">
      <sf:stylesheet sfa:ID="S">
        <sf:graphic-style sfa:ID="G1"><sf:property-map><sf:fill>
          <sf:color sfa:r="0.7" sfa:g="0.95" sfa:b="0.25" sfa:a="1"/>
        </sf:fill></sf:property-map></sf:graphic-style>
      </sf:stylesheet>
      <key:slide-list><key:slide><key:sticky-notes><sf:sticky-note>
        <sf:geometry><sf:naturalSize sfa:w="270" sfa:h="110"/><sf:size sfa:w="270" sfa:h="110"/>
        <sf:position sfa:x="563" sfa:y="491"/></sf:geometry>
        <sf:style><sf:graphic-style-ref sfa:IDREF="G1"/></sf:style>
        <sf:text><sf:text-storage><sf:text-body><sf:p>Divad Nodrat Today, 14:32</sf:p></sf:text-body></sf:text-storage></sf:text>
      </sf:sticky-note></key:sticky-notes></key:slide></key:slide-list></key:presentation>"#;
    let deck = open_bytes(zip_package(&[("index.apxl", xml.as_bytes())], false)).unwrap();
    let note = &deck.slides()[0].comments[0];
    let frame = Frame {
        x: 563.0,
        y: 491.0,
        width: 270.0,
        height: 110.0,
    };
    assert_eq!(note.frame, Some(frame));
    assert_eq!(note.anchor, CommentAnchor::Note);
    let colour = note.color.expect("note fill");
    assert_eq!(
        format!("{:.2} {:.2} {:.2}", colour.red, colour.green, colour.blue),
        "0.70 0.95 0.25"
    );
    assert_eq!(
        (note.author.as_deref(), note.date),
        (None, None),
        "typed text, not stored"
    );
}

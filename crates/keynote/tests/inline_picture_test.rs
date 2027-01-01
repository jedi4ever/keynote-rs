//! Pictures inside a line of text (Keynote 6+): the text storage holds U+FFFC and its
//! attachment table (field 9, `{1: index, 2: object}`) points at a type 2003 object whose
//! field 1 references the picture (3005). The picture becomes a run of its paragraph.

use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};
use keynote::{open_bytes, Frame, Presentation};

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

/// A drawable `{1: geometry {1 position, 2 size, 3 flags, 4 angle}}`.
fn drawable(frame: [f32; 4], flags: u64, angle: f32) -> ProtoWriter {
    let mut geometry = ProtoWriter::new();
    geometry
        .message(1, &pair(frame[0], frame[1]))
        .message(2, &pair(frame[2], frame[3]))
        .varint(3, flags)
        .fixed32(4, angle.to_bits());
    let mut drawable = ProtoWriter::new();
    drawable.message(1, &geometry);
    drawable
}

fn attachment(index: u64, object: u64) -> ProtoWriter {
    let mut e = ProtoWriter::new();
    e.varint(1, index).message(2, &reference(object));
    e
}

/// One slide, one text box (2011) at (100, 50), 300 wide, with the text
/// `A<pic>B` / `<pic>` / `<shape>` / `<group>`: anchors at 1 (picture 40, flipped and turned,
/// cropped by mask 41, adjusted data), 4 (picture 42), 6 (a text shape) and 8 (a group).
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
    add(10, 5, ProtoWriter::new().message(7, &reference(20)));
    let mut inner = ProtoWriter::new();
    inner.message(1, &drawable([100.0, 50.0, 300.0, 0.0], 1, 0.0));
    add(
        20,
        2011,
        ProtoWriter::new().message(1, &inner).message(2, &reference(21)),
    );
    let mut table = ProtoWriter::new();
    for (index, object) in [(1, 30), (4, 31), (6, 32), (8, 33)] {
        table.message(1, &attachment(index, object));
    }
    let text = "A\u{fffc}B\n\u{fffc}\n\u{fffc}\n\u{fffc}";
    add(21, 2001, ProtoWriter::new().string(3, text).message(9, &table));
    for (id, target) in [(30, 40), (31, 42), (32, 50), (33, 60)] {
        let mut object = ProtoWriter::new();
        object
            .message(1, &reference(target))
            .varint(2, 0)
            .fixed32(3, 0)
            .varint(4, 0)
            .fixed32(5, 0);
        add(id, 2003, &object);
    }
    // The stored position of an inline picture is not where it shows.
    add(
        40,
        3005,
        ProtoWriter::new()
            .message(1, &drawable([22.0, 160.0, 80.0, 40.0], 7, 90.0))
            .message(5, &reference(41))
            .message(11, &reference(129))
            .message(15, &reference(130))
            .fixed32(102, 6.5f32.to_bits()),
    );
    add(
        41,
        3006,
        ProtoWriter::new().message(1, &drawable([10.0, 5.0, 60.0, 30.0], 3, 0.0)),
    );
    add(
        42,
        3005,
        ProtoWriter::new()
            .message(1, &drawable([0.0, 0.0, 500.0, 100.0], 3, 0.0))
            .message(11, &reference(129)),
    );
    add(50, 2011, ProtoWriter::new().message(1, &inner));
    add(
        60,
        3008,
        ProtoWriter::new().message(1, &drawable([0.0, 0.0, 10.0, 10.0], 3, 0.0)),
    );
    let mut metadata = ProtoWriter::new();
    for (id, name) in [(129, "pic-129.png"), (130, "pic-adjusted-130.png")] {
        let mut entry = ProtoWriter::new();
        entry.varint(1, id).string(3, name).string(4, name);
        metadata.message(4, &entry);
    }
    add(90, 11006, &metadata);
    let package = zip_package(
        &[
            ("Index/Document.iwa", &w.finish()),
            ("Data/pic-129.png", b"png"),
            ("Data/pic-adjusted-130.png", b"png"),
        ],
        false,
    );
    open_bytes(package).unwrap()
}

#[test]
fn an_inline_picture_is_a_run_at_its_place_with_crop_flip_turn_and_adjusted_data() {
    let deck = deck();
    let block = &deck.slides()[0].text[0];
    let runs = &block.styled[0].runs;
    let texts: Vec<&str> = runs.iter().map(|r| r.text.as_str()).collect();
    assert_eq!(texts, ["A", "", "B"]);
    assert!(runs[0].picture.is_none() && runs[2].picture.is_none());
    let picture = runs[1].picture.as_deref().expect("the anchor holds the picture");
    assert_eq!(picture.entry.as_deref(), Some("Data/pic-adjusted-130.png"));
    let at = |x, y, width, height| Some(Frame { x, y, width, height });
    assert_eq!(
        picture.frame,
        at(0.0, 0.0, 80.0, 40.0),
        "its stored size, at its place"
    );
    assert_eq!(picture.crop, at(10.0, 5.0, 60.0, 30.0));
    assert_eq!(
        picture.baseline,
        Some(6.5),
        "an equation's baseline above its bottom"
    );
    assert_eq!(
        (picture.flip, format!("{:.0}", picture.rotation)),
        ((true, false), "90".to_owned())
    );
}

#[test]
fn a_paragraph_holding_only_a_picture_is_kept_without_stray_anchors_in_the_plain_text() {
    let deck = deck();
    let block = &deck.slides()[0].text[0];
    assert_eq!(
        block.paragraphs,
        ["AB"],
        "no U+FFFC, no empty line for the picture"
    );
    assert_eq!(
        block.styled.len(),
        2,
        "inline text shapes and groups are not read yet"
    );
    let second = &block.styled[1];
    assert_eq!(second.runs.len(), 1);
    let picture = second.runs[0].picture.as_deref().unwrap();
    assert_eq!(picture.entry.as_deref(), Some("Data/pic-129.png"));
    assert_eq!(picture.baseline, None);
    assert!(!block.plain_text().contains('\u{fffc}'));
    // `kn html` must copy the picture's file.
    let entries = deck.slides()[0].text[0].styled.iter().flat_map(|p| p.runs.iter());
    assert_eq!(entries.filter_map(|r| r.picture.as_ref()).count(), 2);
}

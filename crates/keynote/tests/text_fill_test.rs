//! Keynote 6+ text colour: the newer text fill (character property 46) wins over the older
//! font colour (property 7) of the same style.

use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};
use keynote::{open_bytes, Color};

fn reference(id: u64) -> ProtoWriter {
    let mut w = ProtoWriter::new();
    w.varint(1, id);
    w
}

fn color(rgb: [f32; 3]) -> ProtoWriter {
    color_in(rgb, 1)
}

/// A colour in colour space `space` (1 = sRGB, 2 = Display P3).
fn color_in(rgb: [f32; 3], space: u64) -> ProtoWriter {
    let mut w = ProtoWriter::new();
    w.varint(1, 1)
        .varint(12, space)
        .fixed32(3, rgb[0].to_bits())
        .fixed32(4, rgb[1].to_bits())
        .fixed32(5, rgb[2].to_bits())
        .fixed32(6, 1.0_f32.to_bits());
    w
}

/// A deck with one text box whose paragraph style 30 has `props` as character properties.
fn deck_with(props: &ProtoWriter) -> keynote::Presentation {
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
    add(20, 2011, ProtoWriter::new().message(2, &reference(21)));
    add(30, 2022, ProtoWriter::new().message(11, props));
    let mut entry = ProtoWriter::new();
    entry.varint(1, 0).message(2, &reference(30));
    let mut storage = ProtoWriter::new();
    storage
        .string(3, "text")
        .message(5, ProtoWriter::new().message(1, &entry));
    add(21, 2001, &storage);
    open_bytes(zip_package(&[("Index/Document.iwa", &w.finish())], false)).unwrap()
}

fn text_color(deck: &keynote::Presentation) -> Option<Color> {
    deck.slides()[0].text[0].styled[0].runs[0].style.color
}

#[test]
fn the_text_fill_wins_over_the_font_colour() {
    let white = color([1.0, 1.0, 1.0]);
    let black = color([0.0, 0.0, 0.0]);
    let mut both = ProtoWriter::new();
    both.message(7, &white)
        .message(46, ProtoWriter::new().message(1, &black));
    let shown = text_color(&deck_with(&both)).unwrap();
    assert!(
        (shown.red, shown.green, shown.blue) == (0.0, 0.0, 0.0),
        "{shown:?}"
    );

    let mut only_old = ProtoWriter::new();
    only_old.message(7, &white);
    let shown = text_color(&deck_with(&only_old)).unwrap();
    assert!(
        (shown.red, shown.green, shown.blue) == (1.0, 1.0, 1.0),
        "{shown:?}"
    );
}

#[test]
fn display_p3_colours_are_kept_and_convert_to_srgb() {
    let mut props = ProtoWriter::new();
    props.message(7, &color_in([0.858_823_54, 0.231_372_57, 0.149_019_61], 2));
    let stored = text_color(&deck_with(&props)).unwrap();
    assert_eq!(stored.space, keynote::ColorSpace::DisplayP3);
    let shown = stored.to_srgb();
    let bytes = [shown.red, shown.green, shown.blue].map(|c| format!("{:.0}", c * 255.0));
    assert_eq!(bytes, ["238", "34", "13"]);

    let mut srgb = ProtoWriter::new();
    srgb.message(7, &color_in([0.5, 0.25, 0.75], 1));
    let shown = text_color(&deck_with(&srgb)).unwrap();
    assert!(
        (shown.red, shown.green, shown.blue) == (0.5, 0.25, 0.75),
        "{shown:?}"
    );
}

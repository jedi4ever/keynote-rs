//! List labels beyond text (ADR 0047): picture bullets (stored, or named from Keynote's own
//! theme), and the label colour and font a Keynote 6+ list style gives its labels.

use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};
use keynote::{open_bytes, ListLabel, Paragraph};

fn reference(id: u64) -> ProtoWriter {
    let mut r = ProtoWriter::new();
    r.varint(1, id);
    r
}

/// One slide with one text box `a`; its list style (40) is `style`; data record 50 is
/// `record`; `files` are extra package entries.
fn deck(style: &ProtoWriter, record: &ProtoWriter, files: &[(&str, &[u8])]) -> Paragraph {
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
    add(10, 5, ProtoWriter::new().message(7, &reference(20)));
    add(20, 2011, ProtoWriter::new().message(2, &reference(30)));
    let mut entry = ProtoWriter::new();
    entry.varint(1, 0).message(2, &reference(40));
    let mut lists = ProtoWriter::new();
    lists.message(1, &entry);
    add(30, 2001, ProtoWriter::new().string(3, "a").message(7, &lists));
    add(40, 2023, style);
    add(50, 11006, ProtoWriter::new().message(4, record));
    let iwa = w.finish();
    let mut entries: Vec<(&str, &[u8])> = vec![("Index/Document.iwa", &iwa)];
    entries.extend_from_slice(files);
    let deck = open_bytes(zip_package(&entries, false)).unwrap();
    deck.slides()[0].text[0].styled[0].clone()
}

/// A list style whose first level is a picture label with data reference 7.
fn picture_style() -> ProtoWriter {
    let mut picture = ProtoWriter::new();
    picture.message(3, &reference(7));
    let mut style = ProtoWriter::new();
    style.varint(11, 1).message(17, &picture);
    style
}

#[test]
fn a_stored_picture_bullet_names_its_package_entry() {
    let mut record = ProtoWriter::new();
    record.varint(1, 7).string(3, "dot.png").string(4, "dot-12.png");
    let paragraph = deck(&picture_style(), &record, &[("Data/dot-12.png", b"png")]);
    assert_eq!(
        paragraph.label,
        Some(ListLabel::Image(Some("Data/dot-12.png".into())))
    );
    assert_eq!(paragraph.label_asset, None);
}

#[test]
fn a_theme_picture_bullet_keeps_the_name_of_the_picture_keynote_ships() {
    let mut record = ProtoWriter::new();
    record
        .varint(1, 7)
        .string(3, "bullet_gbutton_gray.png")
        .string(5, "Bullets/bullet_gbutton_gray");
    let paragraph = deck(&picture_style(), &record, &[]);
    assert_eq!(paragraph.label, Some(ListLabel::Image(None)));
    assert_eq!(
        paragraph.label_asset.as_deref(),
        Some("Bullets/bullet_gbutton_gray")
    );
}

/// List style field 21 is one colour for every level's label, field 23 the label font.
#[test]
fn labels_take_the_colour_and_font_of_their_list_style() {
    let mut colour = ProtoWriter::new();
    colour
        .varint(1, 1)
        .fixed32(3, 0.2f32.to_bits())
        .fixed32(4, 0.6f32.to_bits())
        .fixed32(5, 0.8f32.to_bits())
        .fixed32(6, 1f32.to_bits());
    let mut style = ProtoWriter::new();
    style
        .varint(11, 2)
        .string(16, "•")
        .message(21, &colour)
        .string(23, "ZapfDingbatsITC");
    let paragraph = deck(&style, &ProtoWriter::new(), &[]);
    let c = paragraph.label_color.expect("label colour");
    assert_eq!(
        format!("{:.1} {:.1} {:.1}", c.red, c.green, c.blue),
        "0.2 0.6 0.8"
    );
    assert_eq!(paragraph.label_font.as_deref(), Some("ZapfDingbatsITC"));
}

#[test]
fn labels_without_their_own_colour_or_font_follow_the_text() {
    let mut style = ProtoWriter::new();
    style.varint(11, 2).string(16, "•");
    let paragraph = deck(&style, &ProtoWriter::new(), &[]);
    assert_eq!((paragraph.label_color, paragraph.label_font), (None, None));
}

//! Character effects of Keynote 6+ text (ADR 0038): character properties 10-14, 18-19, 21,
//! 26 and 27, and the text storage's language table (field 19).

use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};
use keynote::{open_bytes, Capitals, Run, Script, TextLine};

fn reference(id: u64) -> ProtoWriter {
    let mut w = ProtoWriter::new();
    w.varint(1, id);
    w
}

fn color(rgb: [f32; 3]) -> ProtoWriter {
    let mut w = ProtoWriter::new();
    w.varint(1, 1)
        .fixed32(3, rgb[0].to_bits())
        .fixed32(4, rgb[1].to_bits())
        .fixed32(5, rgb[2].to_bits())
        .fixed32(6, 1.0_f32.to_bits());
    w
}

/// A shadow `{1 colour, 2 angle, 3 offset, 4 blur, 5 opacity, 6 shown}`.
fn shadow(shown: u64) -> ProtoWriter {
    let mut w = ProtoWriter::new();
    w.message(1, &color([0.0, 0.0, 0.0]))
        .fixed32(2, 90f32.to_bits())
        .fixed32(3, 2f32.to_bits())
        .varint(4, 3)
        .fixed32(5, 0.5f32.to_bits())
        .varint(6, shown);
    w
}

/// Text "aaaabbbbcccc": paragraph style 30 (`paragraph` as its character properties),
/// character style 32 (`own`) on "bbbb"; language table `fr` from 0, none from 8.
fn runs(paragraph: &ProtoWriter, own: &ProtoWriter) -> Vec<Run> {
    let mut w = IwaWriter::new();
    let mut add = |id: u64, type_id: u32, payload: &ProtoWriter| {
        w.object(&ArchiveSpec {
            identifier: id,
            messages: vec![(type_id, payload.finish())],
            references: vec![],
        });
    };
    add(1, 1, ProtoWriter::new().message(2, &reference(2)));
    let slide_list = ProtoWriter::new().message(2, &reference(3)).clone();
    add(2, 2, ProtoWriter::new().message(3, &slide_list));
    add(3, 4, ProtoWriter::new().message(2, &reference(10)));
    add(10, 5, ProtoWriter::new().message(7, &reference(20)));
    add(20, 2011, ProtoWriter::new().message(2, &reference(21)));
    add(30, 2022, ProtoWriter::new().message(11, paragraph));
    add(32, 2021, ProtoWriter::new().message(11, own));
    let entry = |index: u64, object: Option<u64>| {
        let mut e = ProtoWriter::new();
        e.varint(1, index);
        if let Some(object) = object {
            e.message(2, &reference(object));
        }
        e
    };
    let language = |index: u64, tag: Option<&str>| {
        let mut e = ProtoWriter::new();
        e.varint(1, index);
        if let Some(tag) = tag {
            e.string(2, tag);
        }
        e
    };
    let mut storage = ProtoWriter::new();
    storage
        .string(3, "aaaabbbbcccc")
        .message(5, ProtoWriter::new().message(1, &entry(0, Some(30))))
        .message(
            8,
            ProtoWriter::new()
                .message(1, &entry(0, None))
                .message(1, &entry(4, Some(32)))
                .message(1, &entry(8, None)),
        )
        .message(
            19,
            ProtoWriter::new()
                .message(1, &language(0, Some("fr")))
                .message(1, &language(8, None)),
        );
    add(21, 2001, &storage);
    let deck = open_bytes(zip_package(&[("Index/Document.iwa", &w.finish())], false)).unwrap();
    deck.slides()[0].text[0].styled[0].runs.clone()
}

#[test]
fn keynote_6_character_effects_are_read_from_both_chains() {
    let mut paragraph = ProtoWriter::new();
    paragraph
        .fixed32(3, 20f32.to_bits())
        .varint(10, 0)
        .varint(11, 1)
        .varint(12, 0)
        .varint(13, 0)
        .fixed32(14, 0f32.to_bits())
        .fixed32(19, 0f32.to_bits())
        .message(21, &shadow(0))
        .fixed32(27, 0.05f32.to_bits());
    let mut own = ProtoWriter::new();
    own.varint(10, 1)
        .varint(11, 0)
        .varint(12, 2)
        .varint(13, 2)
        .fixed32(14, 3f32.to_bits())
        .message(18, &color([1.0, 0.0, 0.0]))
        .fixed32(19, 1f32.to_bits())
        .message(21, &shadow(1))
        .message(26, &color([1.0, 1.0, 0.0]));
    let runs = runs(&paragraph, &own);
    let texts: Vec<&str> = runs.iter().map(|r| r.text.as_str()).collect();
    assert_eq!(texts, ["aaaa", "bbbb", "cccc"]);
    let plain = &runs[0].style.effects;
    assert_eq!(format!("{:.3}", plain.tracking.unwrap()), "0.050");
    assert_eq!(
        (plain.underline, plain.strikethrough),
        (Some(TextLine::Single), Some(TextLine::None))
    );
    assert_eq!(
        (plain.script, plain.capitals),
        (Some(Script::Normal), Some(Capitals::Normal))
    );
    assert_eq!((plain.outline, plain.shadow.as_ref()), (Some(false), None));
    assert_eq!(plain.language.as_deref(), Some("fr"));
    let own = &runs[1].style.effects;
    assert_eq!(
        (own.underline, own.strikethrough),
        (Some(TextLine::None), Some(TextLine::Double))
    );
    assert_eq!(
        (own.script, own.capitals),
        (Some(Script::Superscript), Some(Capitals::SmallCaps))
    );
    assert_eq!((own.baseline_shift, own.outline), (Some(3.0), Some(true)));
    let shadow = own.shadow.as_ref().unwrap();
    assert_eq!(
        format!(
            "{:.1} {:.1} {:.1} {:.2}",
            shadow.dx, shadow.dy, shadow.blur, shadow.color.alpha
        ),
        "0.0 2.0 3.0 0.50"
    );
    assert!(own.highlight.is_some());
    assert_eq!(runs[2].style.effects.language, None);
}

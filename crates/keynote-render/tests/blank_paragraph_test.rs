//! Empty paragraphs between text keep their line: Keynote shows the gap, so the paragraph
//! after them carries their count and the page draws that many empty lines.

use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};
use keynote::open_bytes;

fn reference(id: u64) -> ProtoWriter {
    let mut w = ProtoWriter::new();
    w.varint(1, id);
    w
}

/// An attribute table `{1: {1: index, 2: {1: object}}}*`; object 0 = none.
fn attribute_table(entries: &[(u64, u64)]) -> ProtoWriter {
    let mut table = ProtoWriter::new();
    for (index, object) in entries {
        let mut entry = ProtoWriter::new();
        entry.varint(1, *index);
        if *object != 0 {
            entry.message(2, &reference(*object));
        }
        table.message(1, &entry);
    }
    table
}

/// A deck with one text box holding `text`; with `styles`, paragraph style 30 (Helvetica
/// 20) on all of it and character style 32 (Courier 40) on the characters `styles` names.
fn deck(text: &str, styles: &[(u64, u64)]) -> keynote::Presentation {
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
    let mut storage = ProtoWriter::new();
    storage.string(3, text);
    if !styles.is_empty() {
        storage.message(5, &attribute_table(&[(0, 30)]));
        storage.message(8, &attribute_table(styles));
        let mut helvetica = ProtoWriter::new();
        helvetica.fixed32(3, 20f32.to_bits()).string(5, "Helvetica");
        add(30, 2022, ProtoWriter::new().message(11, &helvetica));
        let mut courier = ProtoWriter::new();
        courier.fixed32(3, 40f32.to_bits()).string(5, "Courier");
        add(32, 2021, ProtoWriter::new().message(11, &courier));
    }
    add(21, 2001, &storage);
    open_bytes(zip_package(&[("Index/Document.iwa", &w.finish())], false)).unwrap()
}

#[test]
fn empty_paragraphs_are_counted_on_the_next_one_and_drawn_as_empty_lines() {
    let deck = deck("one\n\n\ntwo\nthree\n", &[]);
    let block = &deck.slides()[0].text[0];
    assert_eq!(block.paragraphs, ["one", "two", "three"]);
    let blanks: Vec<u32> = block.styled.iter().map(|p| p.blank_before).collect();
    assert_eq!(blanks, [0, 2, 0]);

    let html = keynote_render::slide_html(&deck, 0, &|entry| entry.to_owned());
    assert_eq!(html.matches("<br></p>").count(), 2, "{html}");
}

/// An empty line is as tall as the text before it, whatever the text after it is set in
/// and whatever size the empty paragraph itself stores (thumbs: a large title over a small
/// line; 12 pt spacer paragraphs between 24 pt items drawn as 24 pt lines).
#[test]
fn an_empty_line_is_drawn_in_the_font_and_size_of_the_text_before_it() {
    // "one" in Courier 40, then two empty paragraphs and "two" in Helvetica 20.
    let deck = deck("one\n\n\ntwo\n", &[(0, 32), (3, 0)]);
    let two = &deck.slides()[0].text[0].styled[1];
    let own: Vec<_> = two
        .blank_styles
        .iter()
        .map(|s| (s.font.as_deref(), s.size))
        .collect();
    assert_eq!(own, [(Some("Courier"), Some(40.0)); 2]);

    let html = keynote_render::slide_html(&deck, 0, &|entry| entry.to_owned());
    let lines: Vec<&str> = html.split("<p ").filter(|p| p.contains("<br></p>")).collect();
    assert_eq!(lines.len(), 2, "{html}");
    for line in lines {
        assert!(line.contains("*40px") && line.contains("'Courier'"), "{line}");
    }
}

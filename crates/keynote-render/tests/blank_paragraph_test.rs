//! Empty paragraphs between text keep their line: Keynote shows the gap, so the paragraph
//! after them carries their count and the page draws that many empty lines.

use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};
use keynote::open_bytes;

fn reference(id: u64) -> ProtoWriter {
    let mut w = ProtoWriter::new();
    w.varint(1, id);
    w
}

fn deck(text: &str) -> keynote::Presentation {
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
    add(21, 2001, ProtoWriter::new().string(3, text));
    open_bytes(zip_package(&[("Index/Document.iwa", &w.finish())], false)).unwrap()
}

#[test]
fn empty_paragraphs_are_counted_on_the_next_one_and_drawn_as_empty_lines() {
    let deck = deck("one\n\n\ntwo\nthree\n");
    let block = &deck.slides()[0].text[0];
    assert_eq!(block.paragraphs, ["one", "two", "three"]);
    let blanks: Vec<u32> = block.styled.iter().map(|p| p.blank_before).collect();
    assert_eq!(blanks, [0, 2, 0]);

    let html = keynote_render::slide_html(&deck, 0, &|entry| entry.to_owned());
    assert_eq!(html.matches("<br></p>").count(), 2, "{html}");
}

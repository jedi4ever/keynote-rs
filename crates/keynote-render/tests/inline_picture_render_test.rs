//! A picture inside a line of text (ADR 0050) is drawn in the line: an inline box of its
//! visible part at the stored size on the baseline, scaled with shrink-to-fit text (`--k`),
//! no wider than the column; its file is copied with the page.

use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};
use keynote::open_bytes;
use keynote_render::PresentationExt as _;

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

fn drawable(frame: [f32; 4], flags: u64) -> ProtoWriter {
    let mut geometry = ProtoWriter::new();
    geometry
        .message(1, &pair(frame[0], frame[1]))
        .message(2, &pair(frame[2], frame[3]))
        .varint(3, flags);
    let mut drawable = ProtoWriter::new();
    drawable.message(1, &geometry);
    drawable
}

/// A text box at (100, 50), 300 wide, text `A<pic>B`: picture 40 (80 x 40, flipped, cropped
/// to 60 x 30 at (10, 5) by mask 41).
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
    let tree = ProtoWriter::new().message(2, &reference(3)).clone();
    add(2, 2, ProtoWriter::new().message(3, &tree));
    add(3, 4, ProtoWriter::new().message(2, &reference(10)));
    add(10, 5, ProtoWriter::new().message(7, &reference(20)));
    let mut inner = ProtoWriter::new();
    inner.message(1, &drawable([100.0, 50.0, 300.0, 200.0], 3));
    add(
        20,
        2011,
        ProtoWriter::new().message(1, &inner).message(2, &reference(21)),
    );
    let mut entry = ProtoWriter::new();
    entry.varint(1, 1).message(2, &reference(30));
    let table = ProtoWriter::new().message(1, &entry).clone();
    add(
        21,
        2001,
        ProtoWriter::new().string(3, "A\u{fffc}B").message(9, &table),
    );
    add(
        30,
        2003,
        ProtoWriter::new().message(1, &reference(40)).varint(2, 0),
    );
    add(
        40,
        3005,
        ProtoWriter::new()
            .message(1, &drawable([22.0, 160.0, 80.0, 40.0], 7))
            .message(5, &reference(41))
            .message(11, &reference(129))
            .fixed32(102, 6.5f32.to_bits()),
    );
    add(
        41,
        3006,
        ProtoWriter::new().message(1, &drawable([10.0, 5.0, 60.0, 30.0], 3)),
    );
    let mut data = ProtoWriter::new();
    data.varint(1, 129)
        .string(3, "logo.png")
        .string(4, "logo-129.png");
    add(90, 11006, ProtoWriter::new().message(4, &data));
    let files = [
        ("Index/Document.iwa", w.finish()),
        ("Data/logo-129.png", b"png".to_vec()),
    ];
    let files: Vec<(&str, &[u8])> = files.iter().map(|(n, d)| (*n, d.as_slice())).collect();
    open_bytes(zip_package(&files, false)).unwrap()
}

#[test]
fn an_inline_picture_sits_in_the_line_between_its_neighbours() {
    let deck = deck();
    let html = keynote_render::slide_html(&deck, 0, &|entry| entry.to_owned());
    let a = html.find(">A</span>").expect("text before");
    let picture = html
        .find("<span class=\"inline-media\" style=\"width:calc(var(--k,1)*60px);aspect-ratio:60/30")
        .expect("the visible part at its stored size, scaled with the text");
    let b = html.find(">B</span>").expect("text after");
    assert!(a < picture && picture < b, "{html}");
    let img = &html[picture..];
    assert!(
        img.contains(
            "src=\"Data/logo-129.png\" style=\"left:-16.667%;top:-16.667%;width:133.333%;height:133.333%;transform:scale(-1,1)\""
        ),
        "the full picture placed in shares of the visible box, flipped: {img}"
    );
    assert!(
        deck.to_html().contains(".inline-media{"),
        "its box rules are in the page"
    );
    // An equation (picture field 102: baseline 6.5 above the picture's bottom, 40 - 6.5 = 33.5
    // from its top) stands on that baseline: 1.5 above the bottom of the visible part (5 + 30).
    assert!(img.contains(";vertical-align:calc(var(--k,1)*-1.5px)"), "{img}");
}

#[test]
fn the_picture_file_is_copied_with_the_page() {
    let deck = deck();
    let entries = keynote_render::used_entries_for(&deck, &[0]);
    assert!(entries.contains("Data/logo-129.png"), "{entries:?}");
}

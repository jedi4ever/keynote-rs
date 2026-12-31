use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};
use keynote::{open_bytes, Color, Fill, GradientKind};

fn reference(id: u64) -> ProtoWriter {
    let mut r = ProtoWriter::new();
    r.varint(1, id);
    r
}

fn color(red: f32, green: f32, blue: f32) -> ProtoWriter {
    let mut c = ProtoWriter::new();
    c.varint(1, 1)
        .fixed32(3, red.to_bits())
        .fixed32(4, green.to_bits())
        .fixed32(5, blue.to_bits())
        .fixed32(6, 1f32.to_bits());
    c
}

/// A slide style (9) whose properties (field 11) hold `fill` in field 1.
fn style(fill: &ProtoWriter) -> ProtoWriter {
    let mut properties = ProtoWriter::new();
    properties.message(1, fill);
    let mut style = ProtoWriter::new();
    style.message(11, &properties);
    style
}

#[test]
fn iwa_backgrounds_come_from_the_slide_style_else_the_master_and_masters_keep_their_objects() {
    let mut w = IwaWriter::new();
    let mut add = |id: u64, type_id: u32, payload: &ProtoWriter| {
        w.object(&ArchiveSpec {
            identifier: id,
            messages: vec![(type_id, payload.finish())],
            references: vec![],
        });
    };
    add(1, 1, ProtoWriter::new().message(2, &reference(2)));
    // Show: slide tree in field 3 (two slides), theme in field 2 (one master).
    let mut tree = ProtoWriter::new();
    tree.message(2, &reference(3)).message(2, &reference(4));
    add(
        2,
        2,
        ProtoWriter::new().message(3, &tree).message(2, &reference(5)),
    );
    add(3, 4, ProtoWriter::new().message(2, &reference(10)));
    add(4, 4, ProtoWriter::new().message(2, &reference(11)));
    add(5, 10, ProtoWriter::new().message(2, &reference(6)));
    add(6, 4, ProtoWriter::new().message(2, &reference(12)));
    // Slide 10 has its own linear gradient; slide 11 has a style without a fill.
    let mut stop_a = ProtoWriter::new();
    stop_a
        .message(1, &color(1.0, 0.0, 0.0))
        .fixed32(2, 0f32.to_bits());
    let mut stop_b = ProtoWriter::new();
    stop_b
        .message(1, &color(0.0, 0.0, 1.0))
        .fixed32(2, 1f32.to_bits());
    let mut gradient = ProtoWriter::new();
    gradient.varint(1, 0).message(2, &stop_a).message(2, &stop_b);
    add(20, 9, &style(ProtoWriter::new().message(2, &gradient)));
    add(21, 9, &ProtoWriter::new());
    add(
        22,
        9,
        &style(ProtoWriter::new().message(1, &color(0.0, 0.0, 0.0))),
    );
    add(
        10,
        5,
        ProtoWriter::new()
            .message(1, &reference(20))
            .message(17, &reference(12)),
    );
    add(
        11,
        5,
        ProtoWriter::new()
            .message(1, &reference(21))
            .message(17, &reference(12)),
    );
    // The master: a placeholder (a prompt, left out) and a text shape (kept).
    add(
        12,
        5,
        ProtoWriter::new()
            .message(1, &reference(22))
            .message(7, &reference(30))
            .message(7, &reference(31)),
    );
    add(
        30,
        7,
        ProtoWriter::new().message(1, ProtoWriter::new().message(2, &reference(32))),
    );
    add(32, 2001, ProtoWriter::new().string(3, "Click to add title"));
    add(31, 2011, ProtoWriter::new().message(2, &reference(33)));
    add(33, 2001, ProtoWriter::new().string(3, "footer"));
    let deck = open_bytes(zip_package(&[("Index/Document.iwa", &w.finish())], false)).unwrap();
    let red = Color {
        red: 1.0,
        green: 0.0,
        blue: 0.0,
        alpha: 1.0,
        ..Color::default()
    };
    let blue = Color {
        red: 0.0,
        green: 0.0,
        blue: 1.0,
        alpha: 1.0,
        ..Color::default()
    };
    let expected = Fill::Gradient {
        kind: GradientKind::Linear,
        stops: vec![(0.0, red), (1.0, blue)],
        angle: 0.0,
    };
    assert_eq!(deck.slides()[0].background, Some(expected));
    let black = Color {
        red: 0.0,
        green: 0.0,
        blue: 0.0,
        alpha: 1.0,
        ..Color::default()
    };
    assert_eq!(deck.slides()[1].background, Some(Fill::Color(black)));
    let master = &deck.masters()[0];
    let master_text: Vec<_> = master.text.iter().map(|b| b.paragraphs.clone()).collect();
    assert_eq!(master_text, vec![vec!["footer".to_owned()]]);
}

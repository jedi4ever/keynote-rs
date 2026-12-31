use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};
use keynote::{open_bytes, TextLayout, VerticalAlign};

fn reference(id: u64) -> ProtoWriter {
    let mut r = ProtoWriter::new();
    r.varint(1, id);
    r
}

#[test]
fn iwa_text_boxes_take_alignment_shrinking_and_insets_from_the_shape_style_chain() {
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
    let mut shape = ProtoWriter::new();
    shape.message(1, ProtoWriter::new().message(2, &reference(40)));
    shape.message(2, &reference(50));
    add(20, 2011, &shape);
    add(50, 2001, ProtoWriter::new().string(3, "centred"));
    // Own style: bottom aligned; parent: shrink, middle, insets 3 pt.
    let mut info = ProtoWriter::new();
    info.message(3, &reference(41));
    let mut parent_link = ProtoWriter::new();
    parent_link.message(1, &info);
    let mut own = ProtoWriter::new();
    own.message(1, &parent_link)
        .message(11, ProtoWriter::new().varint(2, 2));
    add(40, 2025, &own);
    let mut insets = ProtoWriter::new();
    for side in 1..=4 {
        insets.fixed32(side, 3f32.to_bits());
    }
    let mut parent = ProtoWriter::new();
    parent.message(
        11,
        ProtoWriter::new().varint(1, 1).varint(2, 1).message(6, &insets),
    );
    add(41, 2025, &parent);
    let deck = open_bytes(zip_package(&[("Index/Document.iwa", &w.finish())], false)).unwrap();
    let expected = TextLayout {
        vertical: VerticalAlign::Bottom,
        shrink_to_fit: true,
        insets: Some([3.0; 4]),
        columns: None,
    };
    assert_eq!(deck.slides()[0].text[0].layout, Some(expected));
}

/// A deck whose one text box has shape style 40 with text box properties `props`.
fn layout_of(props: &ProtoWriter) -> Option<TextLayout> {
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
    let mut shape = ProtoWriter::new();
    shape.message(1, ProtoWriter::new().message(2, &reference(40)));
    shape.message(2, &reference(50));
    add(20, 2011, &shape);
    add(50, 2001, ProtoWriter::new().string(3, "columns"));
    add(40, 2025, ProtoWriter::new().message(11, props));
    let deck = open_bytes(zip_package(&[("Index/Document.iwa", &w.finish())], false)).unwrap();
    deck.slides()[0].text[0].layout
}

#[test]
fn iwa_text_boxes_read_equal_columns_and_one_unequal_column_is_none() {
    let mut equal = ProtoWriter::new();
    equal.varint(1, 3).fixed32(2, 0.05f32.to_bits());
    let mut columns = ProtoWriter::new();
    columns.message(1, &equal);
    let layout = layout_of(ProtoWriter::new().message(4, &columns)).unwrap();
    let read = layout.columns.unwrap();
    assert_eq!((read.count, format!("{:.3}", read.gap)), (3, "0.050".to_owned()));
    let mut one = ProtoWriter::new();
    one.fixed32(1, 1f32.to_bits());
    let mut unequal = ProtoWriter::new();
    unequal.message(2, &one);
    assert_eq!(
        layout_of(ProtoWriter::new().message(4, &unequal))
            .unwrap()
            .columns,
        None
    );
    let mut single = ProtoWriter::new();
    single.varint(1, 1);
    let mut columns = ProtoWriter::new();
    columns.message(1, &single);
    assert_eq!(
        layout_of(ProtoWriter::new().message(4, &columns))
            .unwrap()
            .columns,
        None
    );
}

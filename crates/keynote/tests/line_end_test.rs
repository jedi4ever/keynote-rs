use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};
use keynote::{open_bytes, PathOp};

fn reference(id: u64) -> ProtoWriter {
    let mut r = ProtoWriter::new();
    r.varint(1, id);
    r
}

fn pair(a: f32, b: f32) -> ProtoWriter {
    let mut p = ProtoWriter::new();
    p.fixed32(1, a.to_bits()).fixed32(2, b.to_bits());
    p
}

/// Path `{1: elements {1: kind, 2: point}}` through `points` (move, then lines).
fn path(points: &[(f32, f32)], close: bool) -> ProtoWriter {
    let mut path = ProtoWriter::new();
    for (i, (x, y)) in points.iter().enumerate() {
        let mut element = ProtoWriter::new();
        element
            .varint(1, if i == 0 { 1 } else { 2 })
            .message(2, &pair(*x, *y));
        path.message(1, &element);
    }
    if close {
        path.message(1, ProtoWriter::new().varint(1, 5));
    }
    path
}

fn has_point(path: &[PathOp], x: f64, y: f64) -> bool {
    path.iter().any(|op| match *op {
        PathOp::Move(px, py) | PathOp::Line(px, py) => (px - x).abs() < 1e-3 && (py - y).abs() < 1e-3,
        _ => false,
    })
}

#[test]
fn iwa_lines_carry_their_line_end_marks_drawn_at_the_line_ends() {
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
    // A horizontal line from (100, 50) to (200, 50).
    let mut geometry = ProtoWriter::new();
    geometry
        .message(1, &pair(100.0, 50.0))
        .message(2, &pair(100.0, 0.0))
        .varint(3, 3);
    let mut bezier = ProtoWriter::new();
    bezier
        .message(2, &pair(100.0, 0.0))
        .message(3, &path(&[(0.0, 0.0), (100.0, 0.0)], false));
    let mut inner = ProtoWriter::new();
    inner
        .message(1, ProtoWriter::new().message(1, &geometry))
        .message(2, &reference(90))
        .message(3, ProtoWriter::new().message(5, &bezier));
    add(20, 2011, ProtoWriter::new().message(1, &inner));
    // Style: 2 pt black line, end mark a simple arrow, start mark none (empty path).
    let mut color = ProtoWriter::new();
    color.varint(1, 1);
    for field in 3..=6 {
        color.fixed32(field, if field == 6 { 1f32 } else { 0f32 }.to_bits());
    }
    let mut stroke = ProtoWriter::new();
    stroke.message(1, &color).fixed32(2, 2f32.to_bits());
    let mut arrow = ProtoWriter::new();
    arrow
        .message(1, &path(&[(0.0, 0.0), (3.0, 6.0), (6.0, 0.0)], true))
        .message(3, &pair(3.0, 0.0))
        .varint(4, 1)
        .string(5, "simple arrow");
    let mut props = ProtoWriter::new();
    props
        .message(2, &stroke)
        .message(6, &arrow)
        .message(7, ProtoWriter::new().string(5, "none"));
    add(
        90,
        2025,
        ProtoWriter::new().message(1, ProtoWriter::new().message(11, &props)),
    );
    let deck = open_bytes(zip_package(&[("Index/Document.iwa", &w.finish())], false)).unwrap();
    let shape = &deck.slides()[0].shapes[0];
    let stroke = shape.stroke.as_ref().unwrap();
    assert!(stroke.start.is_none());
    let end = stroke.end.as_ref().unwrap();
    assert_eq!((end.end_point, end.filled), ((3.0, 0.0), true));
    assert_eq!(end.name.as_deref(), Some("simple arrow"));
    // The arrow's tip sits on the line's end; its 6-unit base is 9 pt back (2 pt x 0.75).
    let marks = shape.line_end_marks();
    assert_eq!(marks.len(), 1);
    let (mark, filled) = &marks[0];
    assert!(*filled);
    assert!(has_point(mark, 200.0, 50.0), "{mark:?}");
    assert!(
        has_point(mark, 191.0, 45.5) && has_point(mark, 191.0, 54.5),
        "{mark:?}"
    );
}

#[test]
fn keynote_2_5_head_and_tail_line_ends_are_the_end_and_start_marks() {
    let xml = br#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a" key:version="92008102400">
      <sf:stylesheet sfa:ID="S">
        <sf:graphic-style sfa:ID="G1"><sf:property-map>
          <sf:stroke><sf:stroke sf:width="1"><sf:color sfa:r="0" sfa:g="0" sfa:b="0" sfa:a="1"/></sf:stroke></sf:stroke>
          <sf:tailLineEnd><sf:line-end sf:filled="true" sf:identifier="filled arrow">
            <sf:path sfa:path="M 0 0 L 3 6 L 6 0 L 3 1.5 Z M 0 0"/><sf:end-point sfa:x="3" sfa:y="1.5"/>
          </sf:line-end></sf:tailLineEnd>
          <sf:headLineEnd><sf:null/></sf:headLineEnd>
        </sf:property-map></sf:graphic-style>
      </sf:stylesheet>
      <key:slide-list><key:slide><key:page><sf:layers><sf:layer><sf:drawables>
      <sf:shape><sf:geometry><sf:naturalSize sfa:w="100" sfa:h="100"/><sf:size sfa:w="100" sfa:h="100"/>
        <sf:position sfa:x="0" sfa:y="0"/></sf:geometry>
        <sf:style><sf:graphic-style-ref sfa:IDREF="G1"/></sf:style>
        <sf:path><sf:bezier-path><sf:bezier sfa:path="M 0 0 L 100 100"/></sf:bezier-path></sf:path></sf:shape>
      </sf:drawables></sf:layer></sf:layers></key:page></key:slide></key:slide-list></key:presentation>"#;
    let deck = open_bytes(zip_package(&[("index.apxl", xml)], false)).unwrap();
    let shape = &deck.slides()[0].shapes[0];
    let stroke = shape.stroke.as_ref().unwrap();
    assert!(stroke.end.is_none());
    let start = stroke.start.as_ref().unwrap();
    assert_eq!(start.end_point, (3.0, 1.5));
    assert_eq!(start.name.as_deref(), Some("filled arrow"));
    // The start mark points back, away from the line: its tip is on (0, 0).
    let marks = shape.line_end_marks();
    assert_eq!(marks.len(), 1);
    assert!(has_point(&marks[0].0, 0.0, 0.0), "{:?}", marks[0].0);
}

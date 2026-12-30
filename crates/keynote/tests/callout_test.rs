use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};
use keynote::{open_bytes, PathOp, Shape};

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

/// Callout path source `{1: size, 2: tail tip, 3: tail size, 4: corner radius, 5: at centre}`.
fn callout(tip: (f32, f32), tail: f32, radius: f32, at_centre: bool) -> ProtoWriter {
    let mut c = ProtoWriter::new();
    c.message(1, &pair(100.0, 100.0))
        .message(2, &pair(tip.0, tip.1))
        .fixed32(3, tail.to_bits())
        .fixed32(4, radius.to_bits())
        .varint(5, u64::from(at_centre));
    let mut source = ProtoWriter::new();
    source.message(6, &c);
    source
}

/// A 100 x 100 shape at (462, 334) with style 90 and path source `source`.
fn shape(source: &ProtoWriter) -> ProtoWriter {
    let mut geometry = ProtoWriter::new();
    geometry
        .message(1, &pair(462.0, 334.0))
        .message(2, &pair(100.0, 100.0))
        .varint(3, 3);
    let mut drawable = ProtoWriter::new();
    drawable.message(1, &geometry);
    let mut inner = ProtoWriter::new();
    inner
        .message(1, &drawable)
        .message(2, &reference(90))
        .message(3, source);
    let mut outer = ProtoWriter::new();
    outer.message(1, &inner);
    outer
}

/// One slide holding `shapes` (ids 20...), shape style 90 = `props`.
fn deck(shapes: &[ProtoWriter], props: &ProtoWriter) -> Vec<Shape> {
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
    let mut slide = ProtoWriter::new();
    for (id, shape) in (20..).zip(shapes) {
        slide.message(7, &reference(id));
        add(id, 2011, shape);
    }
    add(10, 5, &slide);
    add(
        90,
        2025,
        ProtoWriter::new().message(1, ProtoWriter::new().message(11, props)),
    );
    let deck = open_bytes(zip_package(&[("Index/Document.iwa", &w.finish())], false)).unwrap();
    deck.slides()[0].shapes.clone()
}

/// End points of `path` as `M x y`, `L x y`, `C x y`, `Z`.
fn ends(path: &[PathOp]) -> Vec<(char, f64, f64)> {
    path.iter()
        .map(|op| match *op {
            PathOp::Move(x, y) => ('M', x, y),
            PathOp::Line(x, y) => ('L', x, y),
            PathOp::Curve(_, _, _, _, x, y) => ('C', x, y),
            PathOp::Close => ('Z', 0.0, 0.0),
        })
        .collect()
}

fn assert_ends(path: &[PathOp], expected: &[(char, f64, f64)]) {
    let got = ends(path);
    let same = got.len() == expected.len()
        && got
            .iter()
            .zip(expected)
            .all(|(a, b)| a.0 == b.0 && (a.1 - b.1).abs() < 0.05 && (a.2 - b.2).abs() < 0.05);
    assert!(same, "got {got:?}\nwant {expected:?}");
}

/// libetonyek's path for the first callout of dir 9 `callout-shapes.key` (inches x 72).
const ROUNDED: [(char, f64, f64); 11] = [
    ('M', 526.817, 434.0),
    ('C', 562.003, 398.822),
    ('L', 562.003, 369.18),
    ('C', 526.817, 334.0),
    ('L', 497.182, 334.0),
    ('C', 462.0, 369.18),
    ('L', 462.0, 378.367),
    ('L', 376.625, 413.424),
    ('L', 464.047, 410.638),
    ('C', 497.182, 434.0),
    ('Z', 0.0, 0.0),
];

#[test]
fn iwa_callouts_draw_a_rounded_box_with_a_tail_aimed_at_the_centre() {
    let shapes = deck(
        &[
            shape(&callout((-85.375, 79.425_78), -16.501_29, 35.179_688, true)),
            shape(&callout((-22.960_938, 101.734_38), -18.987_995, 0.0, true)),
        ],
        ProtoWriter::new().message(1, &ProtoWriter::new()),
    );
    assert_eq!(shapes.len(), 2);
    assert_eq!(shapes[0].kind, "callout");
    assert_ends(&shapes[0].path, &ROUNDED);
    // Square corners; the tail's base runs round the bottom left corner.
    assert_ends(
        &shapes[1].path,
        &[
            ('M', 562.0, 434.0),
            ('C', 562.0, 434.0),
            ('L', 562.0, 334.0),
            ('C', 562.0, 334.0),
            ('L', 462.0, 334.0),
            ('C', 462.0, 334.0),
            ('L', 462.0, 400.466),
            ('L', 439.039, 435.734),
            ('L', 466.442, 434.0),
            ('Z', 0.0, 0.0),
        ],
    );
}

#[test]
fn keynote_5_callout2_paths_are_drawn_like_keynote_6_callouts() {
    let xml = br#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a" key:version="92008102400">
      <sf:stylesheet sfa:ID="S">
        <sf:graphic-style sfa:ID="G1"><sf:property-map>
          <sf:fill><sf:color sfa:r="1" sfa:g="0" sfa:b="0" sfa:a="1"/></sf:fill>
        </sf:property-map></sf:graphic-style>
      </sf:stylesheet>
      <key:slide-list><key:slide><key:page><sf:layers><sf:layer><sf:drawables>
      <sf:shape><sf:geometry><sf:naturalSize sfa:w="100" sfa:h="100"/><sf:size sfa:w="100" sfa:h="100"/>
        <sf:position sfa:x="462" sfa:y="334"/></sf:geometry>
        <sf:style><sf:graphic-style-ref sfa:IDREF="G1"/></sf:style>
        <sf:path><sf:callout2-path sf:cornerRadius="35.179688" sf:tailPositionX="-85.375"
          sf:tailPositionY="79.425781" sf:tailSize="-16.501289" sf:tailAtCenter="true">
          <sf:size sfa:w="100" sfa:h="100"/></sf:callout2-path></sf:path></sf:shape>
      </sf:drawables></sf:layer></sf:layers></key:page></key:slide></key:slide-list></key:presentation>"#;
    let deck = open_bytes(zip_package(&[("index.apxl", xml)], false)).unwrap();
    let shape = &deck.slides()[0].shapes[0];
    assert_eq!(shape.kind, "callout");
    assert_ends(&shape.path, &ROUNDED);
}

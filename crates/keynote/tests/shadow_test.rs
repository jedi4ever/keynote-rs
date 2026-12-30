use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};
use keynote::{open_bytes, ShadowKind};

fn reference(id: u64) -> ProtoWriter {
    let mut r = ProtoWriter::new();
    r.varint(1, id);
    r
}

/// Colour `{1: 1, 3..6: r g b a, 12: 1}`.
fn color(rgba: [f32; 4]) -> ProtoWriter {
    let mut c = ProtoWriter::new();
    c.varint(1, 1);
    for (field, value) in (3..).zip(rgba) {
        c.fixed32(field, value.to_bits());
    }
    c.varint(12, 1);
    c
}

/// Shadow `{1: colour, 2: angle, 3: offset, 4: blur, 5: opacity, 6: shown, 7: kind}`.
fn shadow(angle: f32, offset: f32, kind: u64) -> ProtoWriter {
    let mut s = ProtoWriter::new();
    s.message(1, &color([0.0, 0.0, 0.0, 1.0]));
    s.fixed32(2, angle.to_bits());
    s.fixed32(3, offset.to_bits());
    s.varint(4, 6);
    s.fixed32(5, 0.5_f32.to_bits());
    s.varint(6, 1);
    s.varint(7, kind);
    s
}

#[test]
fn iwa_shapes_and_pictures_take_their_shadow_from_the_style() {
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
    add(
        10,
        5,
        ProtoWriter::new()
            .message(7, &reference(20))
            .message(7, &reference(30)),
    );
    // Shape: geometry 100 x 100, shape style 40 with a fill and a drop shadow at 90 degrees.
    let mut geometry = ProtoWriter::new();
    let mut position = ProtoWriter::new();
    position
        .fixed32(1, 10.0_f32.to_bits())
        .fixed32(2, 20.0_f32.to_bits());
    let mut size = ProtoWriter::new();
    size.fixed32(1, 100.0_f32.to_bits())
        .fixed32(2, 100.0_f32.to_bits());
    geometry.message(1, &position).message(2, &size);
    let drawable = {
        let mut d = ProtoWriter::new();
        d.message(1, &geometry);
        d
    };
    let mut inner = ProtoWriter::new();
    inner.message(1, &drawable).message(2, &reference(40));
    let mut shape = ProtoWriter::new();
    shape.message(1, &inner);
    add(20, 2011, &shape);
    let mut props = ProtoWriter::new();
    props.message(1, ProtoWriter::new().message(1, &color([1.0, 0.0, 0.0, 1.0])));
    props.message(4, &shadow(90.0, 8.0, 0));
    add(
        40,
        2025,
        ProtoWriter::new().message(1, ProtoWriter::new().message(11, &props)),
    );
    // Picture: media style 60 (11 -> 3 shadow), a contact shadow.
    add(30, 3005, ProtoWriter::new().message(3, &reference(60)));
    add(
        60,
        3016,
        ProtoWriter::new().message(11, ProtoWriter::new().message(3, &shadow(0.0, 4.0, 1))),
    );
    let deck = open_bytes(zip_package(&[("Index/Document.iwa", &w.finish())], false)).unwrap();
    let slide = &deck.slides()[0];
    let drop = slide.shapes[0].shadow.as_ref().unwrap();
    assert!(drop.dx.abs() < 1e-6 && (drop.dy - 8.0).abs() < 1e-5, "{drop:?}");
    assert!((drop.color.alpha - 0.5).abs() < 1e-6 && (drop.blur - 6.0).abs() < 1e-9);
    assert_eq!(drop.kind, ShadowKind::Drop);
    assert_eq!(slide.media[0].shadow.as_ref().unwrap().kind, ShadowKind::Contact);
}

/// A deck whose slide holds one title placeholder (type 7 -> field 1 shape) of 100 x 100 with
/// shape style 40, painted red when `filled`.
fn placeholder_deck(filled: bool) -> keynote::Presentation {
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
    let mut size = ProtoWriter::new();
    size.fixed32(1, 100.0_f32.to_bits())
        .fixed32(2, 100.0_f32.to_bits());
    let mut position = ProtoWriter::new();
    position
        .fixed32(1, 10.0_f32.to_bits())
        .fixed32(2, 20.0_f32.to_bits());
    let mut geometry = ProtoWriter::new();
    geometry.message(1, &position).message(2, &size);
    let mut drawable = ProtoWriter::new();
    drawable.message(1, &geometry);
    let mut inner = ProtoWriter::new();
    inner.message(1, &drawable).message(2, &reference(40));
    let mut shape = ProtoWriter::new();
    shape.message(1, &inner).message(2, &reference(50));
    add(20, 7, ProtoWriter::new().message(1, &shape));
    let mut props = ProtoWriter::new();
    if filled {
        props.message(1, ProtoWriter::new().message(1, &color([1.0, 0.0, 0.0, 1.0])));
    }
    add(
        40,
        2025,
        ProtoWriter::new().message(1, ProtoWriter::new().message(11, &props)),
    );
    add(50, 2001, ProtoWriter::new().string(3, "Title"));
    open_bytes(zip_package(&[("Index/Document.iwa", &w.finish())], false)).unwrap()
}

#[test]
fn iwa_placeholders_are_drawn_only_when_their_style_paints_them() {
    let filled = placeholder_deck(true);
    let slide = &filled.slides()[0];
    assert_eq!(
        slide.shapes.len(),
        1,
        "a title with a fill colour gets its box drawn"
    );
    assert_eq!(slide.text.len(), 1);
    assert_eq!(placeholder_deck(false).slides()[0].shapes.len(), 0);
}

#[test]
fn keynote_4_5_shapes_take_their_shadow_from_the_graphic_style() {
    let xml = br#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a" key:version="92008102400">
      <sf:stylesheet sfa:ID="S">
        <sf:graphic-style sfa:ID="G1"><sf:property-map>
          <sf:fill><sf:color sfa:r="1" sfa:g="0" sfa:b="0" sfa:a="1"/></sf:fill>
          <sf:shadow><sf:shadow sf:angle="0" sf:offset="5" sf:radius="3" sf:opacity="0.5">
            <sf:color sfa:r="0" sfa:g="0" sfa:b="0" sfa:a="1"/></sf:shadow></sf:shadow>
        </sf:property-map></sf:graphic-style>
      </sf:stylesheet>
      <key:slide-list><key:slide><key:page><sf:layers><sf:layer><sf:drawables>
      <sf:shape><sf:geometry><sf:naturalSize sfa:w="50" sfa:h="40"/><sf:size sfa:w="50" sfa:h="40"/>
        <sf:position sfa:x="0" sfa:y="0"/></sf:geometry>
        <sf:style><sf:graphic-style-ref sfa:IDREF="G1"/></sf:style></sf:shape>
      </sf:drawables></sf:layer></sf:layers></key:page></key:slide></key:slide-list></key:presentation>"#;
    let deck = open_bytes(zip_package(&[("index.apxl", xml)], false)).unwrap();
    let shadow = deck.slides()[0].shapes[0].shadow.clone().unwrap();
    assert!(
        (shadow.dx - 5.0).abs() < 1e-9 && shadow.dy.abs() < 1e-9,
        "{shadow:?}"
    );
    assert!((shadow.blur - 3.0).abs() < 1e-9 && (shadow.color.alpha - 0.5).abs() < 1e-9);
}

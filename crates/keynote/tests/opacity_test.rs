use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};
use keynote::open_bytes;

fn reference(id: u64) -> ProtoWriter {
    let mut r = ProtoWriter::new();
    r.varint(1, id);
    r
}

/// Style properties `{11: {field: value}}`, optionally with a parent (style info 1 -> 3).
fn properties(field: u32, value: Option<f32>, parent: Option<u64>) -> ProtoWriter {
    let mut style = ProtoWriter::new();
    if let Some(parent) = parent {
        style.message(1, ProtoWriter::new().message(3, &reference(parent)));
    }
    if let Some(value) = value {
        style.message(11, ProtoWriter::new().fixed32(field, value.to_bits()));
    }
    style
}

#[test]
fn iwa_pictures_and_text_boxes_take_opacity_from_their_style_or_its_parent() {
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
    // Text box: shape 1 -> 2 style 40 (shape style: 1 graphic style, 11 -> 3 opacity) inherits 41.
    let mut shape = ProtoWriter::new();
    shape.message(1, ProtoWriter::new().message(2, &reference(40)));
    shape.message(2, &reference(50));
    add(20, 2011, &shape);
    add(
        40,
        2025,
        ProtoWriter::new().message(1, &properties(3, None, Some(41))),
    );
    add(
        41,
        2025,
        ProtoWriter::new().message(1, &properties(3, Some(0.4), None)),
    );
    add(50, 2001, ProtoWriter::new().string(3, "faded"));
    // Picture: style at field 3 (media style: 11 -> 2 opacity).
    add(30, 3005, ProtoWriter::new().message(3, &reference(60)));
    add(60, 3016, &properties(2, Some(0.25), None));
    let deck = open_bytes(zip_package(&[("Index/Document.iwa", &w.finish())], false)).unwrap();
    let slide = &deck.slides()[0];
    let text = slide.text[0].opacity.unwrap();
    let picture = slide.media[0].opacity.unwrap();
    assert!(
        (text - 0.4).abs() < 1e-6 && (picture - 0.25).abs() < 1e-6,
        "{text} {picture}"
    );
}

#[test]
fn keynote_4_5_drawables_take_opacity_from_their_graphic_style() {
    let xml = br#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a" key:version="92008102400">
      <sf:stylesheet sfa:ID="S">
        <sf:graphic-style sfa:ID="G1"><sf:property-map>
          <sf:opacity><sf:number sfa:number="0.5" sfa:type="f"/></sf:opacity>
        </sf:property-map></sf:graphic-style>
      </sf:stylesheet>
      <key:slide-list><key:slide><key:page><sf:layers><sf:layer><sf:drawables>
      <sf:shape><sf:style><sf:graphic-style-ref sfa:IDREF="G1"/></sf:style>
        <sf:text><sf:text-storage><sf:text-body><sf:p>half</sf:p></sf:text-body></sf:text-storage></sf:text>
      </sf:shape>
      </sf:drawables></sf:layer></sf:layers></key:page></key:slide></key:slide-list></key:presentation>"#;
    let deck = open_bytes(zip_package(&[("index.apxl", xml)], false)).unwrap();
    assert_eq!(deck.slides()[0].text[0].opacity, Some(0.5));
}

use keynote::{open_bytes, PathOp};

/// A Keynote 5 slide with one group (geometry attributes `geometry`) holding a 100 x 100
/// square at the group's origin; the group is 200 x 200 at (100, 50).
fn square_in_group(geometry: &str) -> Vec<PathOp> {
    let xml = format!(
        r#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a" key:version="92008102400">
      <sf:stylesheet sfa:ID="S">
        <sf:graphic-style sfa:ID="G1"><sf:property-map>
          <sf:fill><sf:color sfa:r="1" sfa:g="0" sfa:b="0" sfa:a="1"/></sf:fill>
        </sf:property-map></sf:graphic-style>
      </sf:stylesheet>
      <key:slide-list><key:slide><key:page><sf:layers><sf:layer><sf:drawables>
      <sf:group><sf:geometry {geometry}><sf:naturalSize sfa:w="200" sfa:h="200"/>
        <sf:size sfa:w="200" sfa:h="200"/><sf:position sfa:x="100" sfa:y="50"/></sf:geometry>
      <sf:shape><sf:geometry><sf:naturalSize sfa:w="100" sfa:h="100"/><sf:size sfa:w="100" sfa:h="100"/>
        <sf:position sfa:x="0" sfa:y="0"/></sf:geometry>
        <sf:style><sf:graphic-style-ref sfa:IDREF="G1"/></sf:style>
        <sf:path><sf:bezier-path><sf:bezier sfa:path="M 0 0 L 100 0 L 100 100 L 0 100 Z"/></sf:bezier-path></sf:path></sf:shape>
      </sf:group>
      </sf:drawables></sf:layer></sf:layers></key:page></key:slide></key:slide-list></key:presentation>"#
    );
    let deck = open_bytes(iwork_testkit::zip_package(
        &[("index.apxl", xml.as_bytes())],
        false,
    ))
    .unwrap();
    deck.slides()[0].shapes[0].path.clone()
}

fn first(path: &[PathOp]) -> (f64, f64) {
    match path[0] {
        PathOp::Move(x, y) => (x.round(), y.round()),
        _ => panic!("{path:?}"),
    }
}

#[test]
fn keynote_5_group_flips_move_their_shapes_about_the_group_centre() {
    // Unflipped: the square sits at the group's top left.
    assert_eq!(first(&square_in_group("")), (100.0, 50.0));
    // Flipped vertically: it moves to the bottom left (y 150..250), drawn bottom up.
    let flipped = square_in_group(r#"sf:verticalFlip="true""#);
    assert_eq!(first(&flipped), (100.0, 250.0));
    assert!(flipped.contains(&PathOp::Line(200.0, 250.0)), "{flipped:?}");
    // Flipped horizontally: to the top right (x 200..300).
    assert_eq!(
        first(&square_in_group(r#"sf:horizontalFlip="true""#)),
        (300.0, 50.0)
    );
}

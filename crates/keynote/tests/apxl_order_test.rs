//! Keynote 2-5 drawing order (stored order of the page drawables) and flipped groups.

mod apxl_deck;

use apxl_deck::{layer, master, open, picture, shape, slides, STYLES};
use keynote::{Layer, PathOp};

#[test]
fn slide_objects_are_drawn_in_document_order() {
    let picture = picture("a.jpg");
    let text = r#"<sf:shape><sf:geometry><sf:size sfa:w="50" sfa:h="50"/><sf:position sfa:x="0" sfa:y="0"/></sf:geometry>
      <sf:text><sf:text-storage><sf:text-body><sf:p>words</sf:p></sf:text-body></sf:text-storage></sf:text></sf:shape>"#;
    let page = format!(
        "<key:page><sf:layers>{}</sf:layers></key:page>",
        layer(
            "BGSlideForegroundLayer",
            &format!("{text}{}{picture}", shape(0, 0))
        )
    );
    let deck = open(&format!("{STYLES}{}{}", master(""), slides(&[&page])));
    assert_eq!(
        deck.slides()[0].order,
        vec![Layer::Text(0), Layer::Shape(0), Layer::Media(0)]
    );
}

#[test]
fn a_vertically_flipped_group_mirrors_its_children_inside_the_group() {
    // Group 200 x 200 at (100, 100), flipped top to bottom: a child at the group's top
    // (y 0-100 inside) lands at the bottom (slide y 200-300).
    let group = format!(
        r#"<sf:group><sf:geometry sf:verticalFlip="true"><sf:size sfa:w="200" sfa:h="200"/><sf:position sfa:x="100" sfa:y="100"/></sf:geometry>{}</sf:group>"#,
        shape(0, 0)
    );
    let page = format!(
        "<key:page><sf:layers>{}</sf:layers></key:page>",
        layer("BGSlideForegroundLayer", &group)
    );
    let deck = open(&format!("{STYLES}{}{}", master(""), slides(&[&page])));
    let ys: Vec<f64> = deck.slides()[0].shapes[0]
        .path
        .iter()
        .filter_map(|op| match op {
            PathOp::Move(_, y) | PathOp::Line(_, y) => Some(*y),
            _ => None,
        })
        .collect();
    let (low, high) = ys
        .iter()
        .fold((f64::MAX, f64::MIN), |(l, h), y| (l.min(*y), h.max(*y)));
    assert!(
        (low - 200.0).abs() < 1e-6 && (high - 300.0).abs() < 1e-6,
        "{ys:?}"
    );
}

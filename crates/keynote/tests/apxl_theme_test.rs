//! Keynote 2-5 themes and masters: slide backgrounds from the slide style, master objects
//! from the master's `BGMasterSlideLayer`, theme pictures missing from the package.

mod apxl_deck;

use apxl_deck::{grey, layer, master, open, open_with, picture, shape, slides, STYLES};
use keynote::{Color, Fill, Layer};

#[test]
fn slides_take_their_background_from_their_slide_style_else_the_masters() {
    let deck = open(&format!(
        "{STYLES}{}{}",
        master(""),
        slides(&[r#"<key:style-ref sfa:IDREF="OWN"/>"#, ""])
    ));
    let red = Color {
        green: 0.0,
        blue: 0.0,
        ..grey(1.0)
    };
    let backgrounds: Vec<_> = deck.slides().iter().map(|s| s.background.clone()).collect();
    assert_eq!(
        backgrounds,
        vec![Some(Fill::Color(grey(0.5))), Some(Fill::Color(red))]
    );
}

#[test]
fn master_objects_come_from_the_master_layer_not_the_prototype_layer() {
    let layers = layer(
        "BGMasterSlideLayer",
        &format!(r#"{}<sf:title-placeholder-ref sfa:IDREF="T"/>"#, shape(10, 20)),
    ) + &layer("BGMasterSlidePrototypeLayer", &shape(300, 300));
    let deck = open(&format!("{STYLES}{}{}", master(&layers), slides(&[""])));
    let master = &deck.masters()[0];
    assert_eq!(master.shapes.len(), 1);
    assert_eq!((master.shapes[0].frame.x, master.shapes[0].frame.y), (10.0, 20.0));
    assert_eq!(master.order, vec![Layer::Shape(0)]);
    assert_eq!(master.text.len(), 0, "placeholders are prompts");
}

fn picture_style(id: &str, path: &str) -> String {
    format!(
        r#"<sf:slide-style sfa:ID="{id}"><sf:property-map><sf:fill><sf:textured-fill sf:technique="stretch">
  <sf:filtered-image><sf:unfiltered><sf:size sfa:w="8" sfa:h="8"/><sf:data sf:path="{path}"/></sf:unfiltered></sf:filtered-image>
</sf:textured-fill></sf:fill></sf:property-map></sf:slide-style>"#
    )
}

#[test]
fn picture_backgrounds_need_their_data_in_the_package() {
    let body = format!(
        r#"<sf:stylesheet sfa:ID="S0"><sf:slide-style sfa:ID="MS"/>{}{}</sf:stylesheet>{}{}"#,
        picture_style("IN", "theme-files/paper.jpg"),
        picture_style("OUT", "Shared/paper.jpg"),
        master(""),
        slides(&[
            r#"<key:style-ref sfa:IDREF="IN"/>"#,
            r#"<key:style-ref sfa:IDREF="OUT"/>"#
        ])
    );
    let deck = open_with(&body, &[("theme-files/paper.jpg", b"jpg")]);
    let entry = |i: usize| match &deck.slides()[i].background {
        Some(Fill::Image { entry, .. }) => Some(entry.clone()),
        _ => None,
    };
    assert_eq!(entry(0), Some(Some("theme-files/paper.jpg".to_owned())));
    assert_eq!(
        deck.slides()[1].background,
        None,
        "a Keynote 5 theme asset is not in the file"
    );
}

#[test]
fn master_pictures_missing_from_the_package_are_left_out() {
    let drawables = format!(
        "{}{}{}",
        picture("Shared/line.png"),
        shape(0, 0),
        picture("line.png")
    );
    let body = format!(
        "{STYLES}{}{}",
        master(&layer("BGMasterSlideLayer", &drawables)),
        slides(&[""])
    );
    let deck = open_with(&body, &[("line.png", b"png")]);
    let master = &deck.masters()[0];
    assert_eq!(master.media.len(), 1);
    assert_eq!(master.media[0].entry.as_deref(), Some("line.png"));
    assert_eq!(master.order, vec![Layer::Shape(0), Layer::Media(0)]);
}

/// A theme picture that is not in the file and whose look is measured from Keynote's own
/// thumbnails is drawn as that stand-in, whatever its extension or copy number.
#[test]
fn a_missing_theme_background_with_a_measured_look_is_drawn_as_its_stand_in() {
    let body = format!(
        r#"<sf:stylesheet sfa:ID="S0"><sf:slide-style sfa:ID="MS"/>{}{}</sf:stylesheet>{}{}"#,
        picture_style("DARK", "Shared/Storyboard_plain.tiff"),
        picture_style("COPY", "theme-files/Storyboard_plain-1.jpg"),
        master(""),
        slides(&[
            r#"<key:style-ref sfa:IDREF="DARK"/>"#,
            r#"<key:style-ref sfa:IDREF="COPY"/>"#
        ])
    );
    let deck = open_with(&body, &[]);
    for slide in deck.slides() {
        let Some(Fill::Gradient { stops, .. }) = &slide.background else {
            panic!("{:?}", slide.background);
        };
        assert_eq!(stops.len(), 5);
        assert!((stops[0].1.red - f64::from(0x1a_u8) / 255.0).abs() < 1e-9);
    }
}

//! A picture fill whose data record names an application theme asset (package metadata
//! field 4 entry, field 5) and has no file in the package: the fill keeps the asset's name.

use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};
use keynote::{open_bytes, Fill};

fn reference(id: u64) -> ProtoWriter {
    let mut r = ProtoWriter::new();
    r.varint(1, id);
    r
}

fn deck(asset: &str) -> keynote::Presentation {
    let mut w = IwaWriter::new();
    let mut add = |id: u64, type_id: u32, payload: &ProtoWriter| {
        w.object(&ArchiveSpec {
            identifier: id,
            messages: vec![(type_id, payload.finish())],
            references: vec![],
        });
    };
    add(1, 1, ProtoWriter::new().message(2, &reference(2)));
    let mut tree = ProtoWriter::new();
    tree.message(2, &reference(3));
    add(2, 2, ProtoWriter::new().message(3, &tree));
    add(3, 4, ProtoWriter::new().message(2, &reference(10)));
    // Slide style: properties (11) -> fill (1) -> image (3) -> data reference (6).
    let mut image = ProtoWriter::new();
    image.varint(2, 4).message(6, &reference(40));
    let mut fill = ProtoWriter::new();
    fill.message(3, &image);
    let mut properties = ProtoWriter::new();
    properties.message(1, &fill);
    add(20, 9, ProtoWriter::new().message(11, &properties));
    add(10, 5, ProtoWriter::new().message(1, &reference(20)));
    let mut record = ProtoWriter::new();
    record.varint(1, 40).string(3, "tile.jpeg").string(5, asset);
    add(50, 11006, ProtoWriter::new().message(4, &record));
    open_bytes(zip_package(&[("Index/Document.iwa", &w.finish())], false)).unwrap()
}

#[test]
fn a_theme_picture_that_is_not_in_the_file_keeps_its_name() {
    let deck = deck("Some Theme/unknown_picture_1x1");
    let Some(Fill::Image { entry, asset, .. }) = &deck.slides()[0].background else {
        panic!("{:?}", deck.slides()[0].background);
    };
    assert_eq!(entry.as_deref(), None);
    assert_eq!(asset.as_deref(), Some("Some Theme/unknown_picture_1x1"));
}

/// Keynote's own thumbnails show the "Cotton Paper" background as (247, 246, 240): a theme
/// picture with a measured colour is drawn in it, whatever the case of its theme folder.
#[test]
fn a_known_theme_picture_is_drawn_in_the_colour_keynote_shows() {
    for name in ["white/cotton_paper_hd", "White/Cotton_Paper_HD"] {
        let deck = deck(name);
        let Some(Fill::Color(colour)) = &deck.slides()[0].background else {
            panic!("{:?}", deck.slides()[0].background);
        };
        let bytes = [colour.red, colour.green, colour.blue].map(|v| (v * 255.0).round());
        assert_eq!(format!("{bytes:?}"), "[247.0, 246.0, 240.0]");
    }
}

/// Keynote's thumbnails show the "Gradient" background near black at the top and
/// grey-violet at the bottom: such a picture is drawn as a top-to-bottom gradient.
#[test]
fn a_theme_picture_that_is_not_even_is_drawn_as_a_gradient_from_top_to_bottom() {
    let deck = deck("black/gradient_hd");
    let Some(Fill::Gradient { kind, stops, angle }) = &deck.slides()[0].background else {
        panic!("{:?}", deck.slides()[0].background);
    };
    assert_eq!(*kind, keynote::GradientKind::Linear);
    assert_eq!(
        format!("{:.4}", angle.to_degrees()),
        "-90.0000",
        "first stop at the top"
    );
    let (first, last) = (stops[0], stops[stops.len() - 1]);
    assert_eq!(format!("{:.1} {:.1}", first.0, last.0), "0.0 1.0");
    assert!(first.1.red < 0.05 && last.1.red > 0.4, "{stops:?}");
}

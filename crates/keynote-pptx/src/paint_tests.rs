use keynote::{Color, ColorSpace, GradientKind, PictureScale, Size, Stroke};
use pptx_writer::{Dash, Fill, LineCap};

use super::{fill, line};
use crate::context::testing::with_context;
use crate::Loss;

fn rgb(red: f64, green: f64, blue: f64) -> Color {
    Color {
        red,
        green,
        blue,
        alpha: 1.0,
        space: ColorSpace::Srgb,
    }
}

fn picture(entry: Option<&str>, scale: PictureScale, size: Option<Size>) -> keynote::Fill {
    keynote::Fill::Image {
        entry: entry.map(str::to_owned),
        tile: false,
        scale,
        size,
        asset: None,
        tint: None,
    }
}

#[test]
fn a_keynote_gradient_turns_the_other_way_round() {
    let gradient = keynote::Fill::Gradient {
        kind: GradientKind::Linear,
        stops: vec![(0.0, rgb(1.0, 0.0, 0.0)), (1.0, rgb(0.0, 0.0, 1.0))],
        angle: std::f64::consts::FRAC_PI_2,
    };
    let Fill::Linear { stops, angle } = with_context(|cx| fill(&gradient, 10.0, 10.0, cx)) else {
        panic!()
    };
    assert_eq!(
        format!("{angle:.1}"),
        "-90.0",
        "counter-clockwise 90 (upwards) is clockwise -90"
    );
    assert_eq!((stops[0].color.red, stops[1].color.blue), (255, 255));
}

#[test]
fn a_picture_that_fills_the_area_is_cropped_and_one_that_fits_is_inset() {
    // The picture is 100 x 50 points; the area 100 x 100.
    let size = Some(Size {
        width: 100.0,
        height: 50.0,
    });
    let cover = with_context(|cx| {
        fill(
            &picture(Some("pic.png"), PictureScale::Fill, size),
            100.0,
            100.0,
            cx,
        )
    });
    let Fill::Picture(p) = cover else {
        panic!("{cover:?}")
    };
    assert_eq!(
        p.crop.map(|v| format!("{v:.2}")),
        ["0.25", "0.00", "0.25", "0.00"]
    );
    assert_eq!(p.inset, [0.0; 4]);
    let fit = with_context(|cx| {
        fill(
            &picture(Some("pic.png"), PictureScale::Fit, size),
            100.0,
            100.0,
            cx,
        )
    });
    let Fill::Picture(p) = fit else { panic!() };
    assert_eq!(
        p.inset.map(|v| format!("{v:.2}")),
        ["0.00", "0.25", "0.00", "0.25"]
    );
    let original = with_context(|cx| {
        fill(
            &picture(Some("pic.png"), PictureScale::Original, size),
            50.0,
            100.0,
            cx,
        )
    });
    let Fill::Picture(p) = original else { panic!() };
    assert_eq!(
        (format!("{:.2}", p.crop[0]), format!("{:.2}", p.inset[1])),
        ("0.25".into(), "0.25".into())
    );
    let tiled = with_context(|cx| {
        fill(
            &picture(Some("pic.png"), PictureScale::Tile, size),
            50.0,
            100.0,
            cx,
        )
    });
    let Fill::Picture(p) = tiled else { panic!() };
    assert!(p.tile.is_some());
}

#[test]
fn a_picture_not_in_the_file_is_grey_and_counted() {
    let (fill_missing, left) = with_context(|cx| {
        let f = fill(
            &picture(Some("gone.png"), PictureScale::Stretch, None),
            10.0,
            10.0,
            cx,
        );
        let theme = fill(&picture(None, PictureScale::Fill, None), 10.0, 10.0, cx);
        assert!(matches!(theme, Fill::Solid(_)));
        (f, cx.left_out.clone())
    });
    assert!(matches!(fill_missing, Fill::Solid(c) if c.red == 0xA8));
    assert_eq!(
        (left.count(Loss::MissingPicture), left.count(Loss::ThemePicture)),
        (1, 1)
    );
}

#[test]
fn dashes_become_the_nearest_preset_and_round_ends_stay_round() {
    let stroke = |dashes: Vec<f64>, round: bool| Stroke {
        color: rgb(0.0, 0.0, 0.0),
        width: 2.0,
        dashes,
        round,
        start: None,
        end: None,
    };
    assert_eq!(line(&stroke(vec![], false)).dash, Dash::Solid);
    assert_eq!(line(&stroke(vec![0.0, 4.0], true)).dash, Dash::SystemDot);
    assert_eq!(line(&stroke(vec![6.0, 2.0], false)).dash, Dash::SystemDash);
    assert_eq!(line(&stroke(vec![10.0, 4.0], false)).dash, Dash::Dash);
    assert_eq!(line(&stroke(vec![20.0, 4.0], false)).dash, Dash::LongDash);
    let round = line(&stroke(vec![], true));
    assert_eq!((round.cap, round.width.get()), (LineCap::Round, 2 * 12_700));
}

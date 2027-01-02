use keynote::{Frame, Media, MediaKind, ObjectInfo, PathOp};
use pptx_writer::{Geometry, Item};

use super::media;
use crate::context::testing::with_context;
use crate::Loss;

fn frame(x: f64, y: f64, width: f64, height: f64) -> Frame {
    Frame { x, y, width, height }
}

fn keynote_media(kind: MediaKind, entry: Option<&str>) -> Media {
    Media {
        kind,
        frame: Some(frame(100.0, 100.0, 200.0, 100.0)),
        entry: entry.map(str::to_owned),
        poster: None,
        crop: None,
        playback: None,
        opacity: None,
        shadow: None,
        cutout: None,
        source: None,
        reflection: None,
        info: ObjectInfo::default(),
        flip: (false, false),
        rotation: 0.0,
        baseline: None,
        mask_turn: 0.0,
    }
}

#[test]
fn a_cropped_picture_sits_at_its_visible_part_and_shows_only_that() {
    let mut m = keynote_media(MediaKind::Image, Some("pic.png"));
    m.crop = Some(frame(50.0, 0.0, 100.0, 50.0));
    m.opacity = Some(0.25);
    m.info.description = Some("a chart".into());
    let Some(Item::Picture(p)) = with_context(|cx| media(&m, cx)) else {
        panic!()
    };
    let t = p.transform;
    assert_eq!(
        (
            t.x.to_points(),
            t.y.to_points(),
            t.width.to_points(),
            t.height.to_points()
        ),
        (150.0, 100.0, 100.0, 50.0)
    );
    assert_eq!(
        p.crop.map(|v| format!("{v:.2}")),
        ["0.25", "0.00", "0.25", "0.50"]
    );
    assert_eq!((p.opacity, p.description.as_deref()), (0.25, Some("a chart")));
}

#[test]
fn an_instant_alpha_outline_becomes_the_pictures_shape_in_its_box() {
    let mut m = keynote_media(MediaKind::Image, Some("pic.png"));
    m.crop = Some(frame(10.0, 0.0, 190.0, 100.0));
    m.cutout = Some(vec![
        PathOp::Move(10.0, 0.0),
        PathOp::Line(200.0, 0.0),
        PathOp::Line(100.0, 100.0),
        PathOp::Close,
    ]);
    let Some(Item::Picture(p)) = with_context(|cx| media(&m, cx)) else {
        panic!()
    };
    let Geometry::Path(path) = &p.geometry else {
        panic!("{:?}", p.geometry)
    };
    assert_eq!((path.width, path.height), (190.0, 100.0));
    assert_eq!(
        path.ops[0],
        pptx_writer::PathOp::MoveTo(0.0, 0.0),
        "moved into the visible part"
    );
}

#[test]
fn missing_and_unreadable_pictures_are_counted_not_drawn() {
    let (items, left) = with_context(|cx| {
        let items = [
            media(&keynote_media(MediaKind::Image, Some("gone.png")), cx),
            media(&keynote_media(MediaKind::Image, Some("odd.heic")), cx),
            media(&keynote_media(MediaKind::Image, None), cx),
        ];
        (items, cx.left_out.clone())
    });
    assert!(items.iter().all(Option::is_none));
    assert_eq!(
        (
            left.count(Loss::MissingPicture),
            left.count(Loss::UnreadablePicture)
        ),
        (2, 1)
    );
}

#[test]
fn a_movie_is_embedded_with_a_poster_even_without_one_stored() {
    let movie = keynote_media(MediaKind::Movie, Some("movie.mp4"));
    let Some(Item::Movie(m)) = with_context(|cx| media(&movie, cx)) else {
        panic!()
    };
    assert_eq!(m.media.extension(), "mp4");
    assert_eq!(m.poster.pixel_size(), Some((1, 1)));
    let mut gone = keynote_media(MediaKind::Movie, Some("gone.mov"));
    gone.poster = Some("pic.png".into());
    let (item, left) = with_context(|cx| (media(&gone, cx), cx.left_out.clone()));
    assert!(matches!(item, Some(Item::Picture(_))), "the poster stands in");
    assert_eq!(left.count(Loss::Movie), 1);
}

/// Keynote turns counter-clockwise, DrawingML clockwise; the flip comes before the turn in
/// both. A mask with a turn of its own turns the visible box, and the picture inside stays
/// unturned (counted): DrawingML's crop cannot turn the picture in its box.
#[test]
fn a_flipped_and_turned_picture_or_movie_is_written_flipped_and_turned() {
    let mut m = keynote_media(MediaKind::Image, Some("pic.png"));
    (m.flip, m.rotation) = ((true, false), 30.0);
    let Some(Item::Picture(p)) = with_context(|cx| media(&m, cx)) else {
        panic!()
    };
    let t = p.transform;
    assert_eq!(
        (t.rotation, t.flip_horizontal, t.flip_vertical),
        (-30.0, true, false)
    );
    let mut movie = keynote_media(MediaKind::Movie, Some("movie.mp4"));
    movie.rotation = 90.0;
    let Some(Item::Movie(v)) = with_context(|cx| media(&movie, cx)) else {
        panic!()
    };
    assert_eq!(format!("{:.0}", v.transform.rotation), "-90");
    m.crop = Some(frame(50.0, 0.0, 100.0, 100.0));
    m.mask_turn = -30.0;
    let (item, left) = with_context(|cx| (media(&m, cx), cx.left_out.clone()));
    let Some(Item::Picture(p)) = item else { panic!() };
    assert_eq!(format!("{:.0}", p.transform.rotation.abs()), "0");
    assert_eq!(left.count(Loss::MaskTurn), 1);
}

//! Pictures: placed, cropped, turned, faded, masked, outlined; movies and sounds with a
//! poster.
// Part names are written in lower case by the writer under test.
#![allow(clippy::case_sensitive_file_extension_comparisons)]
mod support;

use pptx_writer::{
    Color, Error, Geometry, Image, Line, MediaFile, Movie, Path, Picture, Presentation, Slide, Transform,
};
use support::{png, pt, Element, Package};

fn frame() -> Transform {
    Transform::new(pt(800.0), pt(100.0), pt(450.0), pt(200.0))
}

fn slide_with(items: Vec<pptx_writer::Item>) -> Package {
    let mut deck = Presentation::new(pt(1920.0), pt(1080.0));
    let mut slide = Slide::new();
    for item in items {
        slide.push(item);
    }
    deck.push(slide);
    Package::read(&deck.to_bytes().unwrap())
}

fn pic(pkg: &Package) -> Element {
    pkg.slide(1).find("p:pic").clone()
}

#[test]
fn a_cropped_picture_shows_only_its_visible_part() {
    let pkg = slide_with(vec![Picture::new(frame(), png(600, 400, [255, 0, 0]))
        .crop(0.25, 0.0, 0.0, 0.5)
        .into()]);
    let pic = pic(&pkg);
    let src = pic.find("p:blipFill").find("a:srcRect");
    assert_eq!(
        (src.at("l"), src.at("t"), src.at("r"), src.at("b")),
        ("25000", "0", "0", "50000")
    );
    assert_eq!(
        pic.find("p:blipFill").child_names(),
        ["a:blip", "a:srcRect", "a:stretch"]
    );
    let off = pic.find("a:off");
    assert_eq!((off.int("x"), off.int("y")), (800 * 12_700, 100 * 12_700));
    let rel = pkg.rel("ppt/slides/slide1.xml", pic.find("a:blip").at("r:embed"));
    assert!(
        rel.target.starts_with("ppt/media/") && rel.target.ends_with(".png"),
        "{}",
        rel.target
    );
}

#[test]
fn a_turned_faded_outlined_picture() {
    let picture = Picture::new(frame().rotated(30.0), png(6, 4, [0, 0, 255]))
        .opacity(0.5)
        .line(Line::new(pt(2.0), Color::rgb(0, 0, 0)))
        .description("chart of sales");
    let pic = pic(&slide_with(vec![picture.into()]));
    assert_eq!(pic.find("a:xfrm").at("rot"), "1800000");
    assert_eq!(pic.find("a:blip").find("a:alphaModFix").at("amt"), "50000");
    assert_eq!(pic.find("a:ln").int("w"), 2 * 12_700);
    assert_eq!(pic.find("p:cNvPr").at("descr"), "chart of sales");
    assert_eq!(pic.find("p:blipFill").find("a:srcRect").attrs.len(), 0);
}

#[test]
fn a_mask_outline_becomes_the_pictures_geometry() {
    let outline = Path::new(4.0, 4.0)
        .move_to(2.0, 0.0)
        .line_to(4.0, 4.0)
        .line_to(0.0, 4.0)
        .close();
    let pic = pic(&slide_with(vec![Picture::new(frame(), png(4, 4, [0, 0, 0]))
        .geometry(Geometry::Path(outline))
        .into()]));
    assert!(!pic.has("a:prstGeom"));
    assert_eq!(pic.find("a:custGeom").all("a:lnTo").len(), 2);
}

#[test]
fn pictures_are_recognised_by_their_bytes_and_measured() {
    let image = png(600, 400, [1, 2, 3]);
    assert_eq!(image.pixel_size(), Some((600, 400)));
    assert_eq!(image.extension(), "png");
    assert!(matches!(
        Image::new(b"not a picture".to_vec()),
        Err(Error::UnknownImageFormat)
    ));
    let jpeg = Image::new(vec![
        0xFF, 0xD8, 0xFF, 0xC0, 0, 17, 8, 0, 20, 0, 30, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    ])
    .unwrap();
    assert_eq!((jpeg.extension(), jpeg.pixel_size()), ("jpeg", Some((30, 20))));
    let gif = Image::new(b"GIF89a\x10\x00\x08\x00".to_vec()).unwrap();
    assert_eq!((gif.extension(), gif.pixel_size()), ("gif", Some((16, 8))));
    assert!(Image::new(vec![0x89, b'P', b'N', b'G'])
        .unwrap()
        .pixel_size()
        .is_none());
}

#[test]
fn a_movie_is_embedded_with_its_poster_and_both_media_relationships() {
    let movie = MediaFile::new(b"....ftypmp42 movie bytes".to_vec(), "mp4").unwrap();
    let pkg = slide_with(vec![Movie::new(frame(), movie, png(4, 3, [9, 9, 9])).into()]);
    let pic = pic(&pkg);
    let nv = pic.find("p:nvPr");
    let video = nv.find("a:videoFile");
    let link = pkg.rel("ppt/slides/slide1.xml", video.at("r:link"));
    assert_eq!(link.kind, "video");
    assert!(link.target.ends_with(".mp4"), "{}", link.target);
    assert_eq!(pkg.content_type(&link.target).unwrap(), "video/mp4");
    let media = pkg.rel("ppt/slides/slide1.xml", nv.find("p14:media").at("r:embed"));
    assert_eq!(
        (media.kind.as_str(), media.target.as_str()),
        ("media", link.target.as_str())
    );
    let poster = pkg.rel("ppt/slides/slide1.xml", pic.find("a:blip").at("r:embed"));
    assert_eq!(poster.kind, "image");
    assert_eq!(
        pic.find("p:cNvPr").find("a:hlinkClick").at("action"),
        "ppaction://media"
    );
}

#[test]
fn a_sound_is_an_audio_file_and_a_movie_used_twice_is_stored_once() {
    let sound = MediaFile::new(b"RIFF....WAVE".to_vec(), "WAV").unwrap();
    assert!(sound.is_audio());
    let poster = png(2, 2, [0, 0, 0]);
    let pkg = slide_with(vec![
        Movie::new(frame(), sound.clone(), poster.clone()).into(),
        Movie::new(frame(), sound, poster).into(),
    ]);
    let slide = pkg.slide(1);
    assert_eq!(slide.all("a:audioFile").len(), 2);
    assert!(!slide.has("a:videoFile"));
    assert_eq!(pkg.media().len(), 2, "one sound, one poster: {:?}", pkg.media());
    let link = pkg.rel("ppt/slides/slide1.xml", slide.find("a:audioFile").at("r:link"));
    assert_eq!(
        (link.kind.as_str(), pkg.content_type(&link.target).unwrap()),
        ("audio", "audio/wav".to_owned())
    );
    assert!(matches!(
        MediaFile::new(vec![1], "exe"),
        Err(Error::UnknownMediaFormat(_))
    ));
}

//! The package as a whole: slide size, parts, relationships, content types, media stored
//! once, hidden slides and the errors a caller can get.
mod support;

use pptx_writer::{Emu, Error, Fill, Picture, Presentation, Shape, Slide, Transform};
use support::{assert_package_complete, png, pt, Package};

fn deck(width: f64, height: f64, slides: usize) -> Presentation {
    let mut deck = Presentation::new(pt(width), pt(height));
    for _ in 0..slides {
        deck.push(Slide::new());
    }
    deck
}

#[test]
fn the_slide_size_is_written_in_emu() {
    let pkg = Package::read(&deck(1920.0, 1080.0, 1).to_bytes().unwrap());
    let size = pkg.xml("ppt/presentation.xml").find("p:sldSz").clone();
    assert_eq!(size.int("cx"), 1920 * 12_700);
    assert_eq!(size.int("cy"), 1080 * 12_700);
    let small = Package::read(&deck(1024.0, 768.0, 1).to_bytes().unwrap());
    assert_eq!(
        small.xml("ppt/presentation.xml").find("p:sldSz").int("cx"),
        1024 * 12_700
    );
}

#[test]
fn every_part_is_typed_and_every_relationship_resolves() {
    let mut d = deck(1024.0, 768.0, 3);
    d.slides[1].notes = Some("notes".into());
    let pkg = Package::read(&d.to_bytes().unwrap());
    assert_package_complete(&pkg);
    let main = pkg
        .rels("")
        .into_iter()
        .find(|r| r.kind == "officeDocument")
        .unwrap();
    assert_eq!(main.target, "ppt/presentation.xml");
    let ct = pkg.content_type("ppt/presentation.xml").unwrap();
    assert!(ct.ends_with("presentation.main+xml"), "{ct}");
    assert!(pkg
        .content_type("ppt/slides/slide3.xml")
        .unwrap()
        .ends_with(".slide+xml"));
}

#[test]
fn slides_are_listed_in_order_each_with_the_one_blank_layout() {
    let pkg = Package::read(&deck(1024.0, 768.0, 3).to_bytes().unwrap());
    let pres = pkg.xml("ppt/presentation.xml");
    let ids = pres.all("p:sldId");
    assert_eq!(ids.len(), 3);
    let targets: Vec<String> = ids
        .iter()
        .map(|s| pkg.rel("ppt/presentation.xml", s.at("r:id")).target)
        .collect();
    assert_eq!(
        targets,
        [
            "ppt/slides/slide1.xml",
            "ppt/slides/slide2.xml",
            "ppt/slides/slide3.xml"
        ]
    );
    assert!(ids.iter().all(|s| s.int("id") >= 256));
    for n in 1..=3 {
        let layout = pkg
            .rels(&format!("ppt/slides/slide{n}.xml"))
            .into_iter()
            .find(|r| r.kind == "slideLayout");
        assert_eq!(layout.unwrap().target, "ppt/slideLayouts/slideLayout1.xml");
    }
    assert_eq!(
        pkg.parts
            .keys()
            .filter(|k| k.starts_with("ppt/slideLayouts/slideLayout"))
            .count(),
        1
    );
    assert_eq!(
        pkg.parts
            .keys()
            .filter(|k| k.starts_with("ppt/slideMasters/slideMaster"))
            .count(),
        1
    );
}

#[test]
fn a_picture_used_many_times_is_stored_once() {
    let mut d = deck(1024.0, 768.0, 2);
    let red = png(4, 4, [255, 0, 0]);
    let frame = Transform::new(pt(10.0), pt(10.0), pt(100.0), pt(100.0));
    for slide in &mut d.slides {
        slide.push(Picture::new(frame, red.clone()));
        slide.push(Picture::new(frame, png(4, 4, [255, 0, 0])));
        slide.push(Shape::rect(frame).fill(Fill::picture(red.clone())));
        slide.background = Some(Fill::picture(red.clone()));
    }
    d.slides[1].push(Picture::new(frame, png(4, 4, [0, 0, 255])));
    let pkg = Package::read(&d.to_bytes().unwrap());
    assert_eq!(pkg.media().len(), 2, "{:?}", pkg.media());
    assert_package_complete(&pkg);
    let images: Vec<_> = pkg
        .rels("ppt/slides/slide1.xml")
        .into_iter()
        .filter(|r| r.kind == "image")
        .collect();
    assert_eq!(
        images.len(),
        1,
        "one relationship per picture per slide: {images:?}"
    );
}

#[test]
fn a_hidden_slide_is_marked_not_shown() {
    let mut d = deck(1024.0, 768.0, 2);
    d.slides[1].hidden = true;
    let pkg = Package::read(&d.to_bytes().unwrap());
    assert_eq!(pkg.slide(1).attr("show"), None);
    assert_eq!(pkg.slide(2).attr("show"), Some("0"));
}

#[test]
fn objects_get_unique_ids_in_drawing_order() {
    let mut d = deck(1024.0, 768.0, 1);
    let frame = Transform::new(pt(0.0), pt(0.0), pt(10.0), pt(10.0));
    d.slides[0].push(Shape::rect(frame));
    d.slides[0].push(Picture::new(frame, png(2, 2, [0, 0, 0])));
    d.slides[0].push(Shape::rect(frame).named("last"));
    let slide = Package::read(&d.to_bytes().unwrap()).slide(1);
    let tree = slide.find("p:spTree");
    assert_eq!(tree.child_names()[2..], ["p:sp", "p:pic", "p:sp"]);
    let ids: Vec<i64> = tree.all("p:cNvPr").iter().map(|c| c.int("id")).collect();
    let mut unique = ids.clone();
    unique.dedup();
    assert_eq!(ids, unique);
    assert_eq!(tree.all("p:cNvPr")[3].at("name"), "last");
}

#[test]
fn a_slide_size_powerpoint_cannot_open_is_an_error() {
    let err = deck(10.0, 768.0, 1).to_bytes().unwrap_err();
    assert!(matches!(err, Error::SlideSize { .. }), "{err}");
    assert!(err.to_string().contains("slide size"), "{err}");
    let err = Presentation::new(Emu::from_points(f64::NAN), pt(768.0))
        .to_bytes()
        .unwrap_err();
    assert!(matches!(err, Error::SlideSize { .. }));
}

#[test]
fn a_deck_without_slides_is_still_a_package() {
    let pkg = Package::read(&deck(1024.0, 768.0, 0).to_bytes().unwrap());
    assert_package_complete(&pkg);
    assert!(pkg.xml("ppt/presentation.xml").all("p:sldId").is_empty());
}

#[test]
fn the_document_title_is_written_escaped() {
    let mut d = deck(1024.0, 768.0, 1);
    d.title = Some("Q&A <draft>".into());
    let pkg = Package::read(&d.to_bytes().unwrap());
    assert_eq!(
        pkg.xml("docProps/core.xml").find("dc:title").text(),
        "Q&A <draft>"
    );
    assert_eq!(pkg.xml("docProps/app.xml").find("Slides").text(), "1");
}

#[test]
fn units_convert_and_never_overflow() {
    assert_eq!(Emu::from_points(1.0).get(), 12_700);
    assert_eq!(Emu::from_pixels(1.0).get(), 9_525);
    assert_eq!(Emu::from_inches(1.0).get(), 914_400);
    assert_eq!(Emu::from_points(f64::NAN).get(), 0);
    assert!(Emu::from_points(f64::INFINITY).get() > 0);
    assert!(Emu::from_points(-1e300).get() < 0);
}

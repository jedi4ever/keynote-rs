//! What belongs to a slide beside its objects: backgrounds, speaker notes, links on runs.
mod support;

use pptx_writer::{
    Color, Fill, GradientStop, Paragraph, Presentation, Run, Shape, Slide, TextBody, Transform,
};
use support::{assert_package_complete, png, pt, Package};

fn deck_of(slides: Vec<Slide>) -> Package {
    let mut deck = Presentation::new(pt(1920.0), pt(1080.0));
    for s in slides {
        deck.push(s);
    }
    let pkg = Package::read(&deck.to_bytes().unwrap());
    assert_package_complete(&pkg);
    pkg
}

#[test]
fn backgrounds_are_colour_gradient_or_picture() {
    let stops = vec![
        GradientStop::new(0.0, Color::rgb(0xFF, 0xEB, 0x3B)),
        GradientStop::new(1.0, Color::rgb(0xE9, 0x1E, 0x63)),
    ];
    let pkg = deck_of(vec![
        Slide::new().background(Fill::solid(Color::rgb(0x1E, 0x88, 0xE5))),
        Slide::new().background(Fill::linear(stops, 90.0)),
        Slide::new().background(Fill::picture(png(16, 9, [120, 60, 0]))),
        Slide::new(),
    ]);
    let bg = |n: usize| pkg.slide(n).find("p:cSld").clone();
    assert_eq!(bg(1).child_names(), ["p:bg", "p:spTree"]);
    assert_eq!(bg(1).find("p:bgPr").find("a:srgbClr").at("val"), "1E88E5");
    assert_eq!(bg(2).find("a:lin").at("ang"), "5400000");
    let blip = bg(3).find("p:bgPr").find("a:blip").clone();
    assert_eq!(pkg.rel("ppt/slides/slide3.xml", blip.at("r:embed")).kind, "image");
    assert!(!bg(4).has("p:bg"), "no background of its own: the master's white");
}

#[test]
fn speaker_notes_get_a_notes_slide_with_one_paragraph_per_line() {
    let notes = "Notes for slide 8: ünïcödé & <angle> \"quotes\"\n\nsecond line";
    let pkg = deck_of(vec![Slide::new(), Slide::new().notes(notes)]);
    assert!(!pkg
        .rels("ppt/slides/slide1.xml")
        .iter()
        .any(|r| r.kind == "notesSlide"));
    let rel = pkg
        .rels("ppt/slides/slide2.xml")
        .into_iter()
        .find(|r| r.kind == "notesSlide")
        .unwrap();
    let page = pkg.xml(&rel.target);
    let body = page.find("p:txBody");
    let lines: Vec<String> = body.all("a:p").iter().map(|p| p.text()).collect();
    assert_eq!(
        lines,
        [
            "Notes for slide 8: ünïcödé & <angle> \"quotes\"",
            "",
            "second line"
        ]
    );
    assert_eq!(page.find("p:ph").at("type"), "body");
    let back = pkg.rels(&rel.target);
    assert!(back
        .iter()
        .any(|r| r.kind == "slide" && r.target == "ppt/slides/slide2.xml"));
    assert!(back.iter().any(|r| r.kind == "notesMaster"));
    let pres = pkg.xml("ppt/presentation.xml");
    assert_eq!(
        pres.child_names()[..3],
        ["p:sldMasterIdLst", "p:notesMasterIdLst", "p:sldIdLst"]
    );
}

#[test]
fn a_link_on_one_run_points_outside_with_its_address_escaped() {
    let url = "https://example.com/?a=1&b=2";
    let para = Paragraph::new()
        .run(Run::new("Go to ").size(28.0))
        .run(Run::new("example.com").size(28.0).link(url));
    let text = TextBody::new().paragraph(para);
    let mut slide = Slide::new();
    slide.push(Shape::text_box(
        Transform::new(pt(100.0), pt(100.0), pt(800.0), pt(100.0)),
        text,
    ));
    let pkg = deck_of(vec![slide]);
    let runs = pkg.slide(1).all("a:r").into_iter().cloned().collect::<Vec<_>>();
    assert!(!runs[0].has("a:hlinkClick"));
    let link = runs[1].find("a:hlinkClick");
    let rel = pkg.rel("ppt/slides/slide1.xml", link.at("r:id"));
    assert!(rel.external);
    assert_eq!((rel.kind.as_str(), rel.target.as_str()), ("hyperlink", url));
    assert!(pkg
        .text("ppt/slides/_rels/slide1.xml.rels")
        .contains("a=1&amp;b=2"));
}

#[test]
fn the_same_link_twice_on_a_slide_shares_one_relationship() {
    let run = || Run::new("x").link("https://example.com/");
    let text = TextBody::new()
        .paragraph(Paragraph::new().run(run()))
        .paragraph(Paragraph::new().run(run()));
    let mut slide = Slide::new();
    slide.push(Shape::text_box(
        Transform::new(pt(0.0), pt(0.0), pt(10.0), pt(10.0)),
        text,
    ));
    let pkg = deck_of(vec![slide]);
    let links = pkg
        .rels("ppt/slides/slide1.xml")
        .into_iter()
        .filter(|r| r.kind == "hyperlink")
        .count();
    assert_eq!(links, 1);
}

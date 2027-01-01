//! Text boxes: paragraphs and runs with font, size, colour, bold, italic, underline,
//! strike-through; alignment, line spacing, indents, bullets by level, line breaks,
//! escaping, insets, anchoring and growing.
mod support;

use pptx_writer::{
    Align, Bullet, Color, Paragraph, Presentation, Run, Shape, Slide, Spacing, Strike, TextBody, Transform,
    Underline,
};
use support::{pt, Element, Package};

fn one_box(body: TextBody) -> Element {
    let mut deck = Presentation::new(pt(1920.0), pt(1080.0));
    let mut slide = Slide::new();
    slide.push(Shape::text_box(
        Transform::new(pt(200.0), pt(150.0), pt(1500.0), pt(700.0)),
        body,
    ));
    deck.push(slide);
    Package::read(&deck.to_bytes().unwrap())
        .slide(1)
        .find("p:sp")
        .clone()
}

fn runs(p: &Element) -> Vec<&Element> {
    p.elements().filter(|e| e.name == "a:r").collect()
}

fn rgb(r: &Element) -> String {
    r.find("a:rPr")
        .find("a:solidFill")
        .find("a:srgbClr")
        .at("val")
        .to_owned()
}

#[test]
fn runs_keep_their_font_size_colour_and_face() {
    let para = Paragraph::new()
        .run(
            Run::new("Serif bold red ")
                .font("Liberation Serif")
                .size(48.0)
                .bold(true)
                .color(Color::rgb(0xC0, 0, 0)),
        )
        .run(
            Run::new("sans italic green ")
                .font("Liberation Sans")
                .size(32.0)
                .italic(true)
                .color(Color::rgb(0, 0xA0, 0)),
        )
        .run(
            Run::new("struck")
                .size(24.0)
                .underline(Underline::Single)
                .strike(Strike::Single),
        );
    let sp = one_box(TextBody::new().paragraph(para));
    assert_eq!(sp.find("p:cNvSpPr").attr("txBox"), Some("1"));
    let p = sp.find("a:p");
    let r = runs(p);
    assert_eq!(r.len(), 3);
    let first = r[0].find("a:rPr");
    assert_eq!(
        (first.at("sz"), first.attr("b"), first.attr("i")),
        ("4800", Some("1"), None)
    );
    assert_eq!(rgb(r[0]), "C00000");
    assert_eq!(first.find("a:latin").at("typeface"), "Liberation Serif");
    assert_eq!(r[0].find("a:t").text(), "Serif bold red ");
    let second = r[1].find("a:rPr");
    assert_eq!(
        (second.at("sz"), second.attr("i"), second.attr("b")),
        ("3200", Some("1"), None)
    );
    assert_eq!(rgb(r[1]), "00A000");
    let third = r[2].find("a:rPr");
    assert_eq!((third.at("u"), third.at("strike")), ("sng", "sngStrike"));
}

#[test]
fn each_paragraph_has_its_own_alignment_and_spacing() {
    let body = TextBody::new()
        .paragraph(Paragraph::new().align(Align::Center).run(Run::new("centred")))
        .paragraph(Paragraph::new().align(Align::Right).run(Run::new("right")))
        .paragraph(
            Paragraph::new()
                .line_spacing(Spacing::Percent(2.0))
                .run(Run::new("double")),
        )
        .paragraph(
            Paragraph::new()
                .line_spacing(Spacing::Points(30.0))
                .space_before(Spacing::Points(6.0))
                .space_after(Spacing::Points(12.5))
                .run(Run::new("exact")),
        );
    let sp = one_box(body);
    let ps = sp.all("a:p");
    let algn: Vec<Option<&str>> = ps.iter().map(|p| p.find("a:pPr").attr("algn")).collect();
    assert_eq!(algn, [Some("ctr"), Some("r"), Some("l"), Some("l")]);
    assert_eq!(ps[2].find("a:lnSpc").find("a:spcPct").at("val"), "200000");
    assert_eq!(ps[3].find("a:lnSpc").find("a:spcPts").at("val"), "3000");
    assert_eq!(ps[3].find("a:spcBef").find("a:spcPts").at("val"), "600");
    assert_eq!(ps[3].find("a:spcAft").find("a:spcPts").at("val"), "1250");
    assert_eq!(
        ps[3].find("a:pPr").child_names(),
        ["a:lnSpc", "a:spcBef", "a:spcAft", "a:buNone"]
    );
}

#[test]
fn bullets_by_level_with_their_own_character_colour_and_indents() {
    let first = Bullet::char("\u{27a4}")
        .color(Color::rgb(0xC0, 0, 0))
        .font("DejaVu Sans")
        .size(0.8);
    let second = Bullet::char("\u{2013}");
    let item = |text: &str, level: u8, bullet: &Bullet, left: f64, hang: f64| {
        Paragraph::new()
            .level(level)
            .indents(pt(left), pt(-hang))
            .bullet(bullet.clone())
            .run(Run::new(text))
    };
    let body = TextBody::new()
        .paragraph(item("First level one", 0, &first, 60.0, 60.0))
        .paragraph(item("Second level a", 1, &second, 160.0, 50.0))
        .paragraph(Paragraph::new().run(Run::new("no bullet")));
    let ps = one_box(body).all("a:p").into_iter().cloned().collect::<Vec<_>>();
    let one = ps[0].find("a:pPr");
    assert_eq!((one.int("marL"), one.int("indent")), (60 * 12_700, -60 * 12_700));
    assert_eq!(one.attr("lvl"), None);
    assert_eq!(one.find("a:buChar").at("char"), "\u{27a4}");
    assert_eq!(one.find("a:buClr").find("a:srgbClr").at("val"), "C00000");
    assert_eq!(one.find("a:buSzPct").at("val"), "80000");
    assert_eq!(one.find("a:buFont").at("typeface"), "DejaVu Sans");
    assert_eq!(
        one.child_names(),
        ["a:buClr", "a:buSzPct", "a:buFont", "a:buChar"]
    );
    let two = ps[1].find("a:pPr");
    assert_eq!((two.at("lvl"), two.int("marL")), ("1", 160 * 12_700));
    assert_eq!(two.find("a:buChar").at("char"), "\u{2013}");
    assert!(ps[2].find("a:pPr").has("a:buNone"));
}

#[test]
fn special_characters_are_escaped_and_breaks_become_line_breaks() {
    let run = Run::new("a < b & \"c\" 'd'\nsecond\u{2028}third\u{1}").size(20.0);
    let p = one_box(TextBody::new().paragraph(Paragraph::new().run(run)));
    let para = p.find("a:p");
    assert_eq!(
        para.all("a:t").iter().map(|t| t.text()).collect::<Vec<_>>(),
        ["a < b & \"c\" 'd'", "second", "third"]
    );
    assert_eq!(para.all("a:br").len(), 2);
    assert_eq!(para.find("a:br").find("a:rPr").at("sz"), "2000");
}

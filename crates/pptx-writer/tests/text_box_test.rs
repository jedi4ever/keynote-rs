//! Text boxes: insets, anchoring, wrapping, growing, columns; character effects and tabs.
mod support;

use pptx_writer::{
    Anchor, Autofit, Caps, Color, Insets, Paragraph, Presentation, Run, Shape, Slide, Strike, TabAlign,
    TabStop, TextBody, Transform, Underline,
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

#[test]
fn the_box_keeps_insets_anchoring_wrapping_and_growth() {
    let body = TextBody::new()
        .insets(Insets::new(pt(1.0), pt(2.0), pt(3.0), pt(4.0)))
        .anchor(Anchor::Middle)
        .wrap(false)
        .autofit(Autofit::Shape)
        .paragraph(Paragraph::new().run(Run::new("x")));
    let body_pr = one_box(body).find("a:bodyPr").clone();
    assert_eq!(
        [
            body_pr.int("lIns"),
            body_pr.int("tIns"),
            body_pr.int("rIns"),
            body_pr.int("bIns")
        ],
        [12_700, 25_400, 38_100, 50_800]
    );
    assert_eq!((body_pr.at("anchor"), body_pr.at("wrap")), ("ctr", "none"));
    assert!(body_pr.has("a:spAutoFit"));
    let shrink = one_box(TextBody::new().autofit(Autofit::Shrink))
        .find("a:bodyPr")
        .clone();
    assert!(shrink.has("a:normAutofit"));
    assert_eq!(shrink.find("a:normAutofit").attrs.len(), 0, "shown at full size");
    let smaller = one_box(TextBody::new().autofit(Autofit::Shrink).font_scale(0.625))
        .find("a:bodyPr")
        .clone();
    assert_eq!(smaller.find("a:normAutofit").at("fontScale"), "62500");
    let fixed = one_box(TextBody::new()).find("a:bodyPr").clone();
    assert_eq!((fixed.at("anchor"), fixed.at("wrap")), ("t", "square"));
    assert!(fixed.has("a:noAutofit"));
}

#[test]
fn an_empty_paragraph_keeps_its_size_and_an_empty_box_has_one_paragraph() {
    let sp = one_box(TextBody::new().paragraph(Paragraph::new().end_size(36.0)));
    assert_eq!(sp.find("a:endParaRPr").at("sz"), "3600");
    assert_eq!(one_box(TextBody::new()).all("a:p").len(), 1);
}

#[test]
fn character_effects_and_tabs_are_written() {
    let run = Run::new("x\ty")
        .caps(Caps::All)
        .letter_spacing(-1.5)
        .baseline(0.3)
        .highlight(Color::rgb(255, 255, 0))
        .color(Color::rgb(1, 2, 3).with_alpha(0.5))
        .lang("fr-FR")
        .underline(Underline::Double)
        .strike(Strike::Double);
    let para = Paragraph::new()
        .tab(TabStop::new(pt(72.0), TabAlign::Right))
        .right_to_left(true)
        .run(run);
    let sp = one_box(TextBody::new().paragraph(para));
    let rpr = sp.find("a:rPr");
    assert_eq!(
        (rpr.at("cap"), rpr.at("spc"), rpr.at("baseline")),
        ("all", "-150", "30000")
    );
    assert_eq!(
        (rpr.at("lang"), rpr.at("u"), rpr.at("strike")),
        ("fr-FR", "dbl", "dblStrike")
    );
    assert_eq!(rpr.find("a:highlight").find("a:srgbClr").at("val"), "FFFF00");
    assert_eq!(rpr.find("a:solidFill").find("a:alpha").at("val"), "50000");
    assert_eq!(rpr.child_names(), ["a:solidFill", "a:highlight"]);
    let ppr = sp.find("a:pPr");
    assert_eq!(ppr.at("rtl"), "1");
    let tab = ppr.find("a:tabLst").find("a:tab");
    assert_eq!((tab.int("pos"), tab.at("algn")), (72 * 12_700, "r"));
    assert_eq!(sp.find("a:t").text(), "x\ty");
}

#[test]
fn columns_and_font_sizes_out_of_range_are_kept_valid() {
    let body = TextBody::new()
        .columns(2, pt(20.0))
        .paragraph(Paragraph::new().run(Run::new("tiny").size(0.1)));
    let sp = one_box(body);
    let body_pr = sp.find("a:bodyPr");
    assert_eq!((body_pr.at("numCol"), body_pr.int("spcCol")), ("2", 20 * 12_700));
    assert_eq!(sp.find("a:rPr").at("sz"), "100");
}

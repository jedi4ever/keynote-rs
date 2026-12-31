//! Keynote 1 text styles: `content` attributes (font, size, colour, alignment), bullets from
//! the master's `prototype-bullets`, title and body layout (facts: `docs/format/apxl1.md`).

mod apxl1_deck;

use apxl1_deck::{grey, master, open, rgb, slide, PLACEHOLDERS};
use keynote::{Alignment, ListLabel, VerticalAlign};

const BULLETS: &str = r#"<prototype-bullets>
  <bullet level="0" marker-type="none" spacing="0"><content font-color="g1" paragraph-alignment="center" font-size="64" font-name="GillSans"/></bullet>
  <bullet level="1" marker-type="character" spacing="18"><content font-color="g0.5" font-size="32" font-name="GillSans"/>
    <character-bullet-style size-technique="relative" size="0.75"><bullet-characters font-color="g1" font-size="18">•</bullet-characters></character-bullet-style></bullet>
  <bullet level="2" marker-type="sequence" spacing="10"><content font-size="20" font-name="GillSans"/>
    <sequence-bullet-style sequence-type="arabic" size-technique="relative" size="1" format-string="%@."/></bullet>
</prototype-bullets>"#;

fn deck(bullets: &str, extra: &str) -> keynote::Presentation {
    let body = format!(
        r#"<drawables><title visibility="tracks-master" vertical-alignment="tracks-master"/>
      <body visibility="tracks-master" vertical-alignment="tracks-master"/>{extra}</drawables><bullets>{bullets}</bullets>"#
    );
    open(
        "",
        &master(&format!("{PLACEHOLDERS}{BULLETS}")),
        &slide(&body),
        &[],
    )
}

#[test]
fn content_attributes_style_the_text_and_align_the_paragraph() {
    let bullets = r#"<bullet level="0" marker-type="inherited"><content font-color="0.2 0.3 0.4"
      paragraph-alignment="right" font-size="48" font-name="Optima-Regular">Title</content></bullet>"#;
    let deck = deck(bullets, "");
    let title = &deck.slides()[0].text[0];
    assert!(title.title);
    let paragraph = &title.styled[0];
    assert_eq!(paragraph.alignment, Some(Alignment::Right));
    let style = &paragraph.runs[0].style;
    assert_eq!(style.font.as_deref(), Some("Optima-Regular"));
    assert_eq!(style.size, Some(48.0));
    assert_eq!(style.color, Some(rgb(0.2, 0.3, 0.4)));
    assert_eq!(title.layout.map(|l| l.vertical), Some(VerticalAlign::Middle));
}

#[test]
fn missing_attributes_come_from_the_master_bullet_of_that_level() {
    let bullets = r#"<bullet level="0" marker-type="inherited"><content>Title</content></bullet>"#;
    let deck = deck(bullets, "");
    let paragraph = &deck.slides()[0].text[0].styled[0];
    assert_eq!(paragraph.alignment, Some(Alignment::Center));
    assert_eq!(paragraph.runs[0].style.size, Some(64.0));
    assert_eq!(paragraph.runs[0].style.color, Some(grey(1.0)));
}

#[test]
fn inherited_markers_take_the_master_bullet_and_spacing() {
    let bullets = r#"<bullet level="1" marker-type="inherited"><content font-size="30">one</content></bullet>
      <bullet level="1" marker-type="character"><content font-size="30">two</content>
        <character-bullet-style size="0.5"><bullet-characters>a</bullet-characters></character-bullet-style></bullet>
      <bullet level="1" marker-type="none"><content>three</content></bullet>
      <bullet level="2" marker-type="inherited"><content>first</content></bullet>
      <bullet level="2" marker-type="inherited"><content>second</content></bullet>
      <bullet level="1" marker-type="image"><content>pic</content><image-bullet-style size="1" image-data="ball.tif"/></bullet>"#;
    let deck = deck(bullets, "");
    let body = &deck.slides()[0].text[0];
    assert!(!body.title);
    assert_eq!(body.layout.map(|l| l.vertical), Some(VerticalAlign::Top));
    let labels: Vec<_> = body.styled.iter().map(|p| p.label.clone()).collect();
    assert_eq!(
        labels,
        vec![
            Some(ListLabel::Bullet("•".into())),
            Some(ListLabel::Bullet("a".into())),
            None,
            Some(ListLabel::Number("1.".into())),
            Some(ListLabel::Number("2.".into())),
            // `ball.tif` is not in this package: the name is kept as the label's
            // missing picture (ADR 0047), like Keynote 2-5 picture labels.
            Some(ListLabel::Image(None)),
        ]
    );
    assert_eq!(body.styled[5].label_asset.as_deref(), Some("ball.tif"));
    let scales: Vec<_> = body.styled.iter().map(|p| p.label_scale).collect();
    assert_eq!(scales[..2], [Some(0.75), Some(0.5)]);
    let levels: Vec<_> = body.styled.iter().map(|p| p.level).collect();
    assert_eq!(levels, vec![0, 0, 0, 1, 1, 0]);
    // `bullet-indentation` gives each level's indent (level 1 = 20, level 2 = 48).
    assert_eq!(body.styled[0].label_indent, Some(20.0));
    assert_eq!(body.styled[3].label_indent, Some(48.0));
    // `spacing` is the space between bullets: none above the first one.
    let spacing: Vec<_> = body.styled.iter().map(|p| p.space_before).collect();
    assert_eq!(spacing[..4], [None, Some(18.0), Some(18.0), Some(10.0)]);
    assert_eq!(body.styled[0].runs[0].style.color, Some(grey(0.5)));
}

#[test]
fn text_boxes_are_styled_by_their_content() {
    let extra = r#"<textbox size="200 35" transformation="1 0 0 1 9.5 192.5"><content font-color="g0"
      paragraph-alignment="center" font-size="28" font-name="Optima-Regular">text zone</content></textbox>"#;
    let deck = deck("", extra);
    let block = &deck.slides()[0].text[0];
    assert_eq!(block.styled[0].alignment, Some(Alignment::Center));
    assert_eq!(block.styled[0].runs[0].style.size, Some(28.0));
    assert_eq!(block.styled[0].runs[0].style.color, Some(grey(0.0)));
}

#[test]
fn hidden_master_placeholders_hide_the_slide_text() {
    let hidden = PLACEHOLDERS.replace(
        r#"visibility="visible" vertical-alignment="middle""#,
        r#"visibility="hidden""#,
    );
    let body = r#"<drawables><title visibility="tracks-master"/><body visibility="visible"/></drawables>
      <bullets><bullet level="0"><content>Title</content></bullet><bullet level="1"><content>one</content></bullet></bullets>"#;
    let deck = open("", &master(&hidden), &slide(body), &[]);
    let text: Vec<_> = deck.slides()[0]
        .text
        .iter()
        .map(|b| b.paragraphs.join("|"))
        .collect();
    assert_eq!(text, vec!["one"]);
}

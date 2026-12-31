//! Keynote 1 paragraph layout: `content` attributes `paragraph-head-indent`,
//! `paragraph-first-line-indent` and `tab-stops` (ADR 0039, `docs/format/apxl1.md`).

mod apxl1_deck;

use apxl1_deck::{master, open, slide, PLACEHOLDERS};
use keynote::{TabAlignment, TabStop};

#[test]
fn content_attributes_hold_indents_and_tab_stops_of_four_kinds() {
    let bullets = r#"<bullet level="0" marker-type="none"><content font-size="30"
      paragraph-head-indent="5" paragraph-first-line-indent="7"
      tab-stops="L 75 D 124.5 R 181.5 C 194.5">a&#9;b</content></bullet>"#;
    let body = format!(
        r#"<drawables><title visibility="tracks-master" vertical-alignment="tracks-master"/>
      <body visibility="tracks-master" vertical-alignment="tracks-master"/></drawables><bullets>{bullets}</bullets>"#
    );
    let deck = open("", &master(PLACEHOLDERS), &slide(&body), &[]);
    let paragraph = &deck.slides()[0].text[0].styled[0];
    assert_eq!(paragraph.left_indent, Some(5.0));
    assert_eq!(paragraph.first_line_indent, Some(7.0));
    let stop = |position, alignment| TabStop { position, alignment };
    assert_eq!(
        paragraph.tab_stops,
        vec![
            stop(75.0, TabAlignment::Left),
            stop(124.5, TabAlignment::Decimal),
            stop(181.5, TabAlignment::Right),
            stop(194.5, TabAlignment::Center),
        ]
    );
}

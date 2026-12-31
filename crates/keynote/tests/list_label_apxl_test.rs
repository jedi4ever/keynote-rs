//! Keynote 2-5 list labels (ADR 0047): picture labels and the label's own character style.

use iwork_testkit::zip_package;
use keynote::{open_bytes, ListLabel, Paragraph};

/// A Keynote 2-5 deck whose list level 1 is a picture label stored at `theme-files/b.png`.
fn apxl_label(files: &[(&str, &[u8])]) -> Paragraph {
    let xml = br#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a" key:version="92008102400">
      <sf:stylesheet sfa:ID="S">
        <sf:liststyle sfa:ID="L1"><sf:property-map>
          <sf:listLabelTypes><sf:array>
            <sf:list-label-typeinfo sf:type="none"/>
            <sf:list-label-typeinfo sf:type="image"><sf:binary sfa:ID="B1"><sf:size sfa:w="88" sfa:h="88"/>
              <sf:data sfa:ID="D1" sf:path="theme-files/b.png"/></sf:binary></sf:list-label-typeinfo>
          </sf:array></sf:listLabelTypes>
        </sf:property-map></sf:liststyle>
        <sf:paragraphstyle sfa:ID="P1"><sf:property-map>
          <sf:listStyle><sf:liststyle-ref sfa:IDREF="L1"/></sf:listStyle>
        </sf:property-map></sf:paragraphstyle>
      </sf:stylesheet>
      <key:slide-list><key:slide><key:page><sf:layers><sf:layer><sf:drawables>
      <sf:shape><sf:text><sf:text-storage><sf:text-body>
        <sf:p sf:style="P1" sf:list-level="1">point</sf:p>
      </sf:text-body></sf:text-storage></sf:text></sf:shape>
      </sf:drawables></sf:layer></sf:layers></key:page></key:slide></key:slide-list></key:presentation>"#;
    let mut entries: Vec<(&str, &[u8])> = vec![("index.apxl", xml)];
    entries.extend_from_slice(files);
    let deck = open_bytes(zip_package(&entries, false)).unwrap();
    deck.slides()[0].text[0].styled[0].clone()
}

#[test]
fn a_keynote_2_5_picture_label_names_its_file() {
    let paragraph = apxl_label(&[("theme-files/b.png", b"png")]);
    assert_eq!(
        paragraph.label,
        Some(ListLabel::Image(Some("theme-files/b.png".into())))
    );
}

#[test]
fn a_keynote_2_5_picture_label_whose_file_is_missing_keeps_its_name() {
    let paragraph = apxl_label(&[]);
    assert_eq!(paragraph.label, Some(ListLabel::Image(None)));
    assert_eq!(paragraph.label_asset.as_deref(), Some("theme-files/b.png"));
}

/// Keynote 2-5 list styles give level N's label its own character style in
/// `labelCharacterStyle{N + 1}` (item 0 is the title level, like the label arrays).
#[test]
fn a_keynote_2_5_label_takes_the_colour_and_font_of_its_character_style() {
    let xml = br#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a" key:version="92008102400">
      <sf:stylesheet sfa:ID="S">
        <sf:liststyle sfa:ID="L1"><sf:property-map>
          <sf:listLabelTypes><sf:array>
            <sf:list-label-typeinfo sf:type="none"/>
            <sf:list-label-typeinfo sf:type="text"><sf:text-label sf:type="bullet" sf:format="&#x2022;"/></sf:list-label-typeinfo>
          </sf:array></sf:listLabelTypes>
          <sf:labelCharacterStyle1><sf:null/></sf:labelCharacterStyle1>
          <sf:labelCharacterStyle2><sf:characterstyle sfa:ID="C1"><sf:property-map>
            <sf:fontColor><sf:color sfa:r="1" sfa:g="0" sfa:b="0" sfa:a="1"/></sf:fontColor>
            <sf:fontName><sf:string sfa:string="ZapfDingbatsITC"/></sf:fontName>
          </sf:property-map></sf:characterstyle></sf:labelCharacterStyle2>
        </sf:property-map></sf:liststyle>
        <sf:paragraphstyle sfa:ID="P1"><sf:property-map>
          <sf:listStyle><sf:liststyle-ref sfa:IDREF="L1"/></sf:listStyle>
        </sf:property-map></sf:paragraphstyle>
      </sf:stylesheet>
      <key:slide-list><key:slide><key:page><sf:layers><sf:layer><sf:drawables>
      <sf:shape><sf:text><sf:text-storage><sf:text-body>
        <sf:p sf:style="P1" sf:list-level="1">point</sf:p>
      </sf:text-body></sf:text-storage></sf:text></sf:shape>
      </sf:drawables></sf:layer></sf:layers></key:page></key:slide></key:slide-list></key:presentation>"#;
    let deck = open_bytes(zip_package(&[("index.apxl", xml)], false)).unwrap();
    let paragraph = &deck.slides()[0].text[0].styled[0];
    let c = paragraph.label_color.expect("label colour");
    assert_eq!(format!("{} {} {}", c.red, c.green, c.blue), "1 0 0");
    assert_eq!(paragraph.label_font.as_deref(), Some("ZapfDingbatsITC"));
}

/// Without a colour of its own the label takes the paragraph style's text colour, not a
/// run's: downloaded decks show black numbers before items that start in red and white
/// bullets before items that start in yellow.
#[test]
fn a_label_without_its_own_colour_takes_the_paragraph_style_colour() {
    let xml = br#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a" key:version="92008102400">
      <sf:stylesheet sfa:ID="S">
        <sf:liststyle sfa:ID="L1"><sf:property-map>
          <sf:listLabelTypes><sf:array>
            <sf:list-label-typeinfo sf:type="none"/>
            <sf:list-label-typeinfo sf:type="text"><sf:text-label sf:type="bullet" sf:format="&#x2022;"/></sf:list-label-typeinfo>
          </sf:array></sf:listLabelTypes>
        </sf:property-map></sf:liststyle>
        <sf:paragraphstyle sfa:ID="P1"><sf:property-map>
          <sf:listStyle><sf:liststyle-ref sfa:IDREF="L1"/></sf:listStyle>
          <sf:fontColor><sf:color sfa:r="0" sfa:g="0" sfa:b="1" sfa:a="1"/></sf:fontColor>
        </sf:property-map></sf:paragraphstyle>
        <sf:characterstyle sfa:ID="C1"><sf:property-map>
          <sf:fontColor><sf:color sfa:r="1" sfa:g="0" sfa:b="0" sfa:a="1"/></sf:fontColor>
        </sf:property-map></sf:characterstyle>
      </sf:stylesheet>
      <key:slide-list><key:slide><key:page><sf:layers><sf:layer><sf:drawables>
      <sf:shape><sf:text><sf:text-storage><sf:text-body>
        <sf:p sf:style="P1" sf:list-level="1"><sf:span sf:style="C1">red</sf:span> blue</sf:p>
      </sf:text-body></sf:text-storage></sf:text></sf:shape>
      </sf:drawables></sf:layer></sf:layers></key:page></key:slide></key:slide-list></key:presentation>"#;
    let deck = open_bytes(zip_package(&[("index.apxl", xml)], false)).unwrap();
    let paragraph = &deck.slides()[0].text[0].styled[0];
    let c = paragraph.label_color.expect("label colour");
    assert_eq!(format!("{} {} {}", c.red, c.green, c.blue), "0 0 1");
    let first = paragraph.runs[0].style.color.expect("run colour");
    assert_eq!(format!("{} {} {}", first.red, first.green, first.blue), "1 0 0");
}

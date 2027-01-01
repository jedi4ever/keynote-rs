//! Keynote 1 backgrounds, master objects and tables (facts: `docs/format/apxl1.md`).

mod apxl1_deck;

use apxl1_deck::{grey, master, open, slide, PLACEHOLDERS};
use keynote::{CellValue, Fill, Frame, Layer, PictureScale};

#[test]
fn slides_show_their_master_background() {
    let colour = master(&format!(
        r#"{PLACEHOLDERS}<background-fill-style fill-type="color" fill-color="0 0 0"/>"#
    ));
    let deck = open("", &colour, &slide(""), &[]);
    assert_eq!(deck.slides()[0].background, Some(Fill::Color(grey(0.0))));
    let picture = master(&format!(
        r#"{PLACEHOLDERS}<background-fill-style fill-type="image" image-data="bk.jpg" image-scale="scale-to-fit"/>"#
    ));
    let deck = open("", &picture, &slide(""), &[("bk.jpg", b"\xff\xd8")]);
    assert_eq!(
        deck.slides()[0].background,
        Some(Fill::Image {
            entry: Some("bk.jpg".into()),
            tile: false,
            scale: PictureScale::Stretch,
            size: None,
            asset: None,
            tint: None,
        })
    );
}

#[test]
fn slides_name_keynote_s_thumbnail_file() {
    let body =
        r#"<thumbnails><thumbnail byte-size="5868" size="60 45" file="thumbs/st0.tiff"/></thumbnails>"#;
    let deck = open("", &master(PLACEHOLDERS), &slide(body), &[]);
    assert_eq!(deck.slides()[0].thumbnail.as_deref(), Some("thumbs/st0.tiff"));
}

#[test]
fn master_objects_are_drawn_on_its_slides_but_not_its_placeholders() {
    let body = r#"<drawables><title size="644 150" location="78 16"/>
      <image locked="true" image-data="photo.tiff" natural-size="800 600"/>
      <textbox size="100 20" transformation="1 0 0 1 5 5"><content>footer</content></textbox></drawables>"#;
    let deck = open("", &master(body), &slide(""), &[("photo.tiff", b"II*\0")]);
    let m = &deck.masters()[0];
    assert_eq!(m.media.len(), 1);
    assert_eq!(
        m.media[0].frame,
        Some(Frame {
            x: 0.0,
            y: 0.0,
            width: 800.0,
            height: 600.0
        })
    );
    assert_eq!(m.text[0].paragraphs, vec!["footer"]);
    assert_eq!(m.order, vec![Layer::Media(0), Layer::Text(0)]);
}

const STICKS: &str = r#"<prototype-plugins><prototype-plugin key="Sticks" transformation="1 0 0 1 0 0"><prototype-data>
  <string>CPTextProperty</string><content font-color="g1" paragraph-alignment="center" font-size="24" font-name="GillSans"/>
  <string>CPStrokePatternProperty</string><dash-style pattern="solid"/>
  <string>CPFillProperty</string><fill-style fill-type="color" fill-color="1 0 0"/>
  <string>CPBorderColorProperty</string><color>g1</color>
  <string>CPStrokeWidthProperty</string><number>2</number>
</prototype-data></prototype-plugin></prototype-plugins>"#;

/// A 2 x 2 grid (x 0, 94, 188; y 0, 50, 100, flipped: y 100 is the top), the top row one
/// merged cell, with every grid segment except the one inside the merged cell.
const TABLE: &str = r#"<drawables><plugin id="plugin-1" transformation="1 0 0 1 413 171"><plugin-data>
  <plugin:table key="root" version="1.2" size="{188, 100}"><dict/>
  <plugin:element tl="1" tr="3" bl="4" br="6" type="text"><plugin:node pos="{0, 100}" ident="1"/>
    <plugin:node pos="{94, 100}" ident="2"/><plugin:node pos="{188, 100}" ident="3"/>
    <plugin:node pos="{0, 50}" ident="4"/><plugin:node pos="{94, 50}" ident="5"/><plugin:node pos="{188, 50}" ident="6"/>
    <content font-size="30" paragraph-alignment="left">Head</content><dict/></plugin:element>
  <plugin:element tl="4" tr="5" bl="7" br="8" type="text"><plugin:node pos="{0, 0}" ident="7"/>
    <plugin:node pos="{94, 0}" ident="8"/><content><![CDATA[true
]]></content><dict/></plugin:element>
  <plugin:element tl="5" tr="6" bl="8" br="9" type="text"><plugin:node pos="{188, 0}" ident="9"/><content/><dict/></plugin:element>
  <plugin:segment direction="horizontal" start="1" end="2"><dict/></plugin:segment>
  <plugin:segment direction="horizontal" start="2" end="3"><dict/></plugin:segment>
  <plugin:segment direction="horizontal" start="4" end="5"><dict/></plugin:segment>
  <plugin:segment direction="horizontal" start="5" end="6"><dict/></plugin:segment>
  <plugin:segment direction="horizontal" start="7" end="8"><dict/></plugin:segment>
  <plugin:segment direction="horizontal" start="8" end="9"><dict/></plugin:segment>
  <plugin:segment direction="vertical" start="1" end="4"><dict/></plugin:segment>
  <plugin:segment direction="vertical" start="3" end="6"><dict/></plugin:segment>
  <plugin:segment direction="vertical" start="4" end="7"><dict/></plugin:segment>
  <plugin:segment direction="vertical" start="5" end="8"><dict/></plugin:segment>
  <plugin:segment direction="vertical" start="6" end="9"><dict/></plugin:segment>
  </plugin:table><string key="MIMEType">application/apple-sticks</string></plugin-data></plugin></drawables>"#;

#[test]
fn sticks_plugins_are_tables_with_spans_sizes_and_styles() {
    let deck = open(
        "",
        &master(&format!("{PLACEHOLDERS}{STICKS}")),
        &slide(TABLE),
        &[],
    );
    let s = &deck.slides()[0];
    assert!(s.text.is_empty(), "cell text is not slide text");
    let table = &s.tables[0];
    assert_eq!((table.rows, table.columns), (2, 2));
    let values: Vec<_> = table.cells.iter().map(|c| c.value.clone()).collect();
    assert_eq!(
        values,
        vec![
            CellValue::Text("Head".into()),
            CellValue::Covered,
            CellValue::Text("true".into()),
            CellValue::Empty
        ]
    );
    assert_eq!(table.cells[0].column_span, 2);
    assert_eq!(
        table.frame,
        Some(Frame {
            x: 413.0,
            y: 171.0,
            width: 188.0,
            height: 100.0
        })
    );
    assert_eq!(table.style.column_widths, vec![94.0, 94.0]);
    assert_eq!(table.style.row_heights, vec![50.0, 50.0]);
    // Own content attributes first, then the master's table text style.
    assert_eq!(table.cells[0].text_style.size, Some(30.0));
    assert_eq!(table.cells[0].alignment, Some(keynote::Alignment::Left));
    assert_eq!(table.cells[2].text_style.size, Some(24.0));
    assert_eq!(table.cells[2].text_style.color, Some(grey(1.0)));
    assert_eq!(table.cells[2].alignment, Some(keynote::Alignment::Center));
    assert!(matches!(table.cells[2].fill, Some(Fill::Color(_))));
    let lines = table.style.lines.as_ref().unwrap();
    let stroke = lines.horizontal(0, 0).unwrap();
    assert_eq!((stroke.width, stroke.color), (2.0, grey(1.0)));
    assert!(lines.vertical(1, 0).is_none(), "inside the merged cell");
    assert!(lines.vertical(1, 1).is_some());
    assert_eq!(s.order, vec![Layer::Table(0)]);
}

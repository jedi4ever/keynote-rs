//! A whole Keynote 2-5 deck (built here) converted: slide size, objects in drawing order,
//! the master's objects under the slide's, notes, skipped slides, and what is not carried
//! over.

use iwork_testkit::zip_package;
use keynote_pptx::convert;
use pptx_writer::{Item, Shape};

const PNG: &[u8] = &[
    137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1, 8, 0, 0, 0, 0, 58,
    126, 155, 85, 0, 0, 0, 10, 73, 68, 65, 84, 8, 215, 99, 104, 0, 0, 0, 130, 0, 129, 221, 67, 106, 244, 0,
    0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
];

const SQUARE: &str = r#"<sf:shape><sf:geometry><sf:size sfa:w="100" sfa:h="50"/><sf:position sfa:x="10" sfa:y="20"/></sf:geometry>
  <sf:path><sf:bezier-path><sf:bezier sfa:path="M 0 0 L 100 0 L 100 50 L 0 50 Z"/></sf:bezier-path></sf:path>
  <sf:style><sf:graphic-style-ref sfa:IDREF="G"/></sf:style></sf:shape>"#;

fn picture(path: &str, x: u32) -> String {
    format!(
        r#"<sf:media><sf:geometry><sf:size sfa:w="40" sfa:h="30"/><sf:position sfa:x="{x}" sfa:y="300"/></sf:geometry>
  <sf:content><sf:image-media><sf:filtered-image><sf:unfiltered><sf:data sf:path="{path}"/></sf:unfiltered></sf:filtered-image></sf:image-media></sf:content></sf:media>"#
    )
}

fn text_box(text: &str) -> String {
    format!(
        r#"<sf:shape><sf:geometry><sf:size sfa:w="300" sfa:h="80"/><sf:position sfa:x="100" sfa:y="100"/></sf:geometry>
  <sf:text><sf:text-storage><sf:text-body><sf:p>{text}</sf:p></sf:text-body></sf:text-storage></sf:text></sf:shape>"#
    )
}

fn deck() -> keynote::Presentation {
    let layer = |drawables: &str| {
        format!("<sf:layers><sf:layer><sf:drawables>{drawables}</sf:drawables></sf:layer></sf:layers>")
    };
    let slide1 = format!(
        "<key:slide><key:page>{}</key:page><key:notes><sf:text-storage><sf:text-body><sf:p>Say hi</sf:p>\
         <sf:p>Smile</sf:p></sf:text-body></sf:text-storage></key:notes><key:master-ref sfa:IDREF=\"M\"/></key:slide>",
        layer(&format!("{SQUARE}{}{}", picture("one.png", 200), text_box("Hello")))
    );
    let slide2 = format!(
        "<key:slide><key:page>{}</key:page><key:master-ref sfa:IDREF=\"M\"/></key:slide>",
        layer(&format!(
            "{}{}",
            picture("missing.png", 0),
            picture("one.png", 60)
        ))
    );
    let master_layer = format!(
        "<sf:layers><sf:layer><sf:type><sf:string sfa:string=\"BGMasterSlideLayer\"/></sf:type><sf:drawables>{}\
         </sf:drawables></sf:layer></sf:layers>",
        text_box("On every slide")
    );
    let xml = format!(
        r#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a" key:version="92008102400"><key:size sfa:w="1024" sfa:h="768"/>
  <sf:stylesheet sfa:ID="S0"><sf:graphic-style sfa:ID="G"><sf:property-map><sf:fill><sf:color sfa:r="0" sfa:g="0" sfa:b="1"/></sf:fill></sf:property-map></sf:graphic-style></sf:stylesheet>
  <key:theme-list><key:theme><key:master-slides><key:master-slide sfa:ID="M" key:name="Plain"><key:page>{master_layer}</key:page></key:master-slide></key:master-slides></key:theme></key:theme-list>
  <key:slide-list>{slide1}{slide2}</key:slide-list></key:presentation>"#
    );
    let entries: [(&str, &[u8]); 2] = [("index.apxl", xml.as_bytes()), ("one.png", PNG)];
    keynote::open_bytes(zip_package(&entries, false)).unwrap()
}

fn texts(items: &[Item]) -> Vec<String> {
    items
        .iter()
        .filter_map(|i| match i {
            Item::Shape(Shape { text: Some(t), .. }) => Some(
                t.paragraphs
                    .iter()
                    .flat_map(|p| &p.runs)
                    .map(|r| r.text.clone())
                    .collect(),
            ),
            _ => None,
        })
        .collect()
}

#[test]
fn the_deck_keeps_its_size_slides_and_drawing_order() {
    let mut deck = deck();
    let all: Vec<usize> = (0..deck.slides().len()).collect();
    let out = convert(&mut deck, &all);
    let pptx = &out.presentation;
    assert_eq!(
        (pptx.width.get(), pptx.height.get()),
        (1024 * 12_700, 768 * 12_700)
    );
    assert_eq!(pptx.slides.len(), 2);
    let items = &pptx.slides[0].items;
    assert_eq!(
        texts(items),
        ["On every slide", "Hello"],
        "the master's text lies under the slide's own"
    );
    let kinds: Vec<&str> = items
        .iter()
        .map(|i| match i {
            Item::Shape(s) if s.text.is_some() => "text",
            Item::Shape(_) => "shape",
            Item::Picture(_) => "picture",
            Item::Table(_) => "table",
            Item::Movie(_) => "movie",
        })
        .collect();
    assert_eq!(kinds, ["text", "shape", "picture", "text"]);
    let Item::Shape(square) = &items[1] else {
        unreachable!()
    };
    assert_eq!(
        (square.transform.x.get(), square.transform.width.get()),
        (10 * 12_700, 100 * 12_700)
    );
    assert_eq!(pptx.slides[0].notes.as_deref(), Some("Say hi\nSmile"));
    assert_eq!(pptx.slides[1].notes, None);
}

#[test]
fn a_picture_not_in_the_file_is_counted_and_a_picture_used_twice_stays_one() {
    let mut deck = deck();
    let out = convert(&mut deck, &[0, 1]);
    let pictures: Vec<_> = out
        .presentation
        .slides
        .iter()
        .flat_map(|s| &s.items)
        .filter(|i| matches!(i, Item::Picture(_)))
        .collect();
    assert_eq!(pictures.len(), 2);
    assert_eq!(
        out.left_out.summary().as_deref(),
        Some("1 picture not in the file")
    );
    let bytes = out.presentation.to_bytes().unwrap();
    let media = zip_entries(&bytes)
        .iter()
        .filter(|n| n.starts_with("ppt/media/"))
        .count();
    assert_eq!(media, 1);
}

#[test]
fn only_the_slides_asked_for_are_written() {
    let mut deck = deck();
    let out = convert(&mut deck, &[1]);
    assert_eq!(out.presentation.slides.len(), 1);
    assert_eq!(
        out.presentation.slides[0]
            .items
            .iter()
            .filter(|i| matches!(i, Item::Picture(_)))
            .count(),
        1
    );
}

fn zip_entries(bytes: &[u8]) -> Vec<String> {
    // Local file headers: signature, then the name at offset 30 with its length at 26.
    let mut names = Vec::new();
    let mut at = 0;
    while let Some(pos) = bytes[at..].windows(4).position(|w| w == b"PK\x03\x04") {
        let start = at + pos;
        let len = usize::from(u16::from_le_bytes([bytes[start + 26], bytes[start + 27]]));
        let extra = usize::from(u16::from_le_bytes([bytes[start + 28], bytes[start + 29]]));
        names.push(String::from_utf8_lossy(&bytes[start + 30..start + 30 + len]).into_owned());
        at = start + 30 + len + extra;
    }
    names
}

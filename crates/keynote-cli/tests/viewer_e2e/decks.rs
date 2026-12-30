//! The decks the browser tests open, built with `iwork-testkit` (Keynote 2-5 XML in a zip):
//! never third-party files.

use std::path::Path;

use iwork_testkit::zip_package;

/// A 1 x 1 white GIF: Keynote's thumbnail of the first slide of `thumbs.key`.
const WHITE_GIF: &[u8] = &[
    0x47, 0x49, 0x46, 0x38, 0x39, 0x61, 0x01, 0x00, 0x01, 0x00, 0x80, 0x00, 0x00, 0xff, 0xff, 0xff, 0x00,
    0x00, 0x00, 0x2c, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x01, 0x00, 0x00, 0x02, 0x02, 0x44, 0x01, 0x00,
    0x3b,
];

/// One slide: a headline and a note, and Keynote's thumbnail when `thumbnail` is set.
fn slide(title: &str, note: &str, thumbnail: Option<&str>) -> String {
    let thumbnail = thumbnail.map_or_else(String::new, |path| {
        format!("<key:thumbnails><sf:data sf:path=\"{path}\"/></key:thumbnails>")
    });
    format!(
        "<key:slide><key:bullets><key:headline key:depth=\"0\"><key:text><sf:text-storage>\
<sf:text-body><sf:layout><sf:p>{title}</sf:p></sf:layout></sf:text-body></sf:text-storage>\
</key:text></key:headline></key:bullets><key:notes><sf:text-storage><sf:text-body>\
<sf:p>{note}</sf:p></sf:text-body></sf:text-storage></key:notes>{thumbnail}</key:slide>"
    )
}

fn presentation(slides: &[String]) -> Vec<u8> {
    format!(
        "<key:presentation xmlns:key=\"k\" xmlns:sf=\"s\" xmlns:sfa=\"a\"><key:slide-list>{}\
</key:slide-list></key:presentation>",
        slides.concat()
    )
    .into_bytes()
}

/// `builds.key`: slide 1 holds a text box (`Built`) with a dissolve build-in on click and a
/// push transition; slide 2 is a headline.
fn builds_deck() -> Vec<u8> {
    let first = "<key:slide><key:stylesheet><sf:styles><sf:slide-style><sf:property-map><sf:transition>\
<sf:transition-attributes key:type=\"apple:push\"/></sf:transition></sf:property-map></sf:slide-style>\
</sf:styles></key:stylesheet><key:page><sf:layers><sf:layer><sf:drawables><sf:shape sfa:ID=\"box\">\
<sf:geometry><sf:size sfa:w=\"300\" sfa:h=\"60\"/><sf:position sfa:x=\"100\" sfa:y=\"100\"/></sf:geometry>\
<sf:text><sf:text-storage><sf:text-body><sf:p>Built</sf:p></sf:text-body></sf:text-storage></sf:text>\
</sf:shape></sf:drawables></sf:layer></sf:layers></key:page><key:events><key:build key:duration=\"0.2\">\
<key:info-ref sfa:IDREF=\"box\"/><key:style key:type=\"apple:dissolve\"><key:animationType>\
<key:number sfa:number=\"1\"/></key:animationType></key:style></key:build></key:events></key:slide>";
    presentation(&[first.to_owned(), slide("After the build", "", None)])
}

/// `five.key`: five slides titled `Slide N title` with notes `Note N`, no thumbnails.
/// `thumbs.key`: slide 1 has Keynote's thumbnail (`thumb.gif`), slide 2 has none.
pub fn write_decks(dir: &Path) {
    let five: Vec<String> = (1..=5)
        .map(|n| slide(&format!("Slide {n} title"), &format!("Note {n}"), None))
        .collect();
    let xml = presentation(&five);
    std::fs::write(dir.join("five.key"), zip_package(&[("index.apxl", &xml)], false)).unwrap();
    let thumbs = [
        slide("With thumbnail", "Has one", Some("thumb.gif")),
        slide("Without thumbnail", "Has none", None),
    ];
    let xml = presentation(&thumbs);
    let entries: [(&str, &[u8]); 2] = [("index.apxl", &xml), ("thumb.gif", WHITE_GIF)];
    std::fs::write(dir.join("thumbs.key"), zip_package(&entries, false)).unwrap();
    let xml = builds_deck();
    std::fs::write(
        dir.join("builds.key"),
        zip_package(&[("index.apxl", &xml)], false),
    )
    .unwrap();
}

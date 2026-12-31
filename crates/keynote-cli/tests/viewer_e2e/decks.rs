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

/// A text box (`box`) of four bullets, two levels (`A`, `A.1`, `B`, `B.1`), with a dissolve
/// build-in delivered as `chunking` (1 by bullet, 2 by bullet group) and `chunks` (Keynote
/// 4-5 build chunks); `transition` goes in the slide style.
fn bullets_slide(chunking: &str, chunks: &str, transition: &str) -> String {
    let p = |level: u32, text: &str| format!("<sf:p sf:list-level=\"{level}\">{text}</sf:p>");
    let body = [p(1, "A"), p(2, "A.1"), p(1, "B"), p(2, "B.1")].concat();
    format!(
        "<key:slide><key:stylesheet><sf:styles><sf:slide-style><sf:property-map>{transition}\
</sf:property-map></sf:slide-style></sf:styles></key:stylesheet><key:page><sf:layers><sf:layer>\
<sf:drawables><sf:shape sfa:ID=\"box\"><sf:geometry><sf:size sfa:w=\"400\" sfa:h=\"300\"/>\
<sf:position sfa:x=\"100\" sfa:y=\"100\"/></sf:geometry><sf:text><sf:text-storage><sf:text-body>{body}\
</sf:text-body></sf:text-storage></sf:text></sf:shape></sf:drawables></sf:layer></sf:layers></key:page>\
<key:events><key:build sfa:ID=\"b\" key:chunking=\"{chunking}\" key:duration=\"0.1\"><key:info-ref sfa:IDREF=\"box\"/>\
<key:style key:type=\"apple:dissolve\"><key:animationType><key:number sfa:number=\"1\"/></key:animationType>\
</key:style></key:build></key:events><key:build-chunks>{chunks}</key:build-chunks></key:slide>"
    )
}

/// `bullets.key`: slide 1 builds its bullets one by one (Keynote 2-3: no chunks) and leaves
/// with a 2 s push from the left (direction 10); slide 2 builds them by bullet group (two
/// Keynote 4-5 chunks); slide 3 is a headline.
fn bullets_deck() -> Vec<u8> {
    let push = "<sf:transition><sf:transition-attributes key:type=\"apple:push\"><key:direction>\
<key:number sfa:number=\"10\"/></key:direction><key:animationDuration><key:number sfa:number=\"2\"/>\
</key:animationDuration></sf:transition-attributes></sf:transition>";
    let chunk = "<key:build-chunk key:duration=\"-1\" key:delay=\"-1\" key:auto-defers-to-parent=\"true\" \
key:referent-defers-to-parent=\"true\"><key:parent-build-ref sfa:IDREF=\"b\"/></key:build-chunk>";
    presentation(&[
        bullets_slide("1", "", push),
        bullets_slide("2", &chunk.repeat(2), ""),
        slide("After the bullets", "", None),
    ])
}

/// `five.key`: five slides titled `Slide N title` with notes `Note N`, no thumbnails.
/// `thumbs.key`: slide 1 has Keynote's thumbnail (`thumb.gif`), slide 2 has none.
pub fn write_decks(dir: &Path) {
    let xml = bullets_deck();
    std::fs::write(
        dir.join("bullets.key"),
        zip_package(&[("index.apxl", &xml)], false),
    )
    .unwrap();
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
    // `show.key`: three slides, the second indented under the first, played once.
    let show = String::from_utf8(presentation(&[
        slide("Top", "", None),
        slide("Inside", "", None).replacen("<key:slide>", "<key:slide key:depth=\"1\">", 1),
        slide("Top again", "", None),
    ]))
    .unwrap()
    .replacen(
        "<key:presentation ",
        "<key:presentation key:play-mode=\"interactive\" key:mode=\"once\" key:kiosk-slide-delay=\"5\" ",
        1,
    );
    std::fs::write(
        dir.join("show.key"),
        zip_package(&[("index.apxl", show.as_bytes())], false),
    )
    .unwrap();
}

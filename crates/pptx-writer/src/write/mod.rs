//! Writing the package: every part, the relationships between them, the content types
//! and the zip (ECMA-376 Part 2, Open Packaging Conventions).

mod drawing;
mod fixed;
mod line;
mod objects;
mod paint;
mod rels;
mod run;
mod slide;
mod table;
mod text;
mod xml;

use std::fmt::Write as _;

use std::io::{Seek, Write};

use rels::{MediaStore, Rels};
use xml::{esc, HEAD, NS};

use crate::{Error, Presentation};

const PML: &str = "application/vnd.openxmlformats-officedocument.presentationml";
const THEME: &str = "application/vnd.openxmlformats-officedocument.theme+xml";
/// Each side of a slide: 1 to 56 inches (`ST_SlideSizeCoordinate`).
const SLIDE_SIDE: std::ops::RangeInclusive<i64> = 914_400..=51_206_400;

/// Parts in the order written, with the content type each overrides.
#[derive(Default)]
struct Parts {
    list: Vec<(String, Vec<u8>)>,
    overrides: Vec<(String, String)>,
}

impl Parts {
    fn put(&mut self, name: &str, content_type: Option<&str>, body: String) {
        if let Some(ct) = content_type {
            self.overrides.push((format!("/{name}"), ct.to_owned()));
        }
        self.list.push((name.to_owned(), body.into_bytes()));
    }
}

/// Writes `deck` as a .pptx package.
pub(crate) fn package<W: Write + Seek>(deck: &Presentation, out: W) -> Result<(), Error> {
    let (width, height) = (deck.width.get(), deck.height.get());
    if !SLIDE_SIDE.contains(&width) || !SLIDE_SIDE.contains(&height) {
        return Err(Error::SlideSize {
            width: deck.width,
            height: deck.height,
        });
    }
    let mut parts = Parts::default();
    let mut media = MediaStore::default();
    let has_notes = deck.slides.iter().any(|s| s.notes.is_some());
    let mut rels = Rels::default();
    let master = rels.office("slideMaster", "slideMasters/slideMaster1.xml");
    rels.office("theme", "theme/theme1.xml");
    rels.office("presProps", "presProps.xml");
    let notes_master = has_notes.then(|| rels.office("notesMaster", "notesMasters/notesMaster1.xml"));
    let mut slide_ids = String::new();
    for (i, slide) in deck.slides.iter().enumerate() {
        let n = i + 1;
        let rid = rels.office("slide", &format!("slides/slide{n}.xml"));
        let _ = write!(slide_ids, "<p:sldId id=\"{}\" r:id=\"{rid}\"/>", 255 + n);
        for (name, body) in slide::slide_parts(slide, n, (width, height), &mut media) {
            let ct = if name.contains("/_rels/") {
                None
            } else if name.starts_with("ppt/notesSlides/") {
                Some(format!("{PML}.notesSlide+xml"))
            } else {
                Some(format!("{PML}.slide+xml"))
            };
            parts.put(&name, ct.as_deref(), body);
        }
    }
    let notes_list = notes_master
        .map(|id| format!("<p:notesMasterIdLst><p:notesMasterId r:id=\"{id}\"/></p:notesMasterIdLst>"))
        .unwrap_or_default();
    let presentation = format!(
        "{HEAD}<p:presentation {NS} saveSubsetFonts=\"1\"><p:sldMasterIdLst><p:sldMasterId id=\"2147483648\" \
         r:id=\"{master}\"/></p:sldMasterIdLst>{notes_list}<p:sldIdLst>{slide_ids}</p:sldIdLst>\
         <p:sldSz cx=\"{width}\" cy=\"{height}\"/><p:notesSz cx=\"6858000\" cy=\"9144000\"/></p:presentation>"
    );
    parts.put(
        "ppt/presentation.xml",
        Some(&format!("{PML}.presentation.main+xml")),
        presentation,
    );
    parts.put("ppt/_rels/presentation.xml.rels", None, rels.xml());
    fixed_parts(&mut parts, deck, has_notes);
    write_zip(out, &parts, &media)
}

fn fixed_parts(parts: &mut Parts, deck: &Presentation, has_notes: bool) {
    let props = format!("{HEAD}<p:presentationPr {NS}/>");
    parts.put("ppt/presProps.xml", Some(&format!("{PML}.presProps+xml")), props);
    parts.put(
        "ppt/slideMasters/slideMaster1.xml",
        Some(&format!("{PML}.slideMaster+xml")),
        fixed::master(),
    );
    let mut master = Rels::default();
    master.office("slideLayout", "../slideLayouts/slideLayout1.xml");
    master.office("theme", "../theme/theme1.xml");
    parts.put("ppt/slideMasters/_rels/slideMaster1.xml.rels", None, master.xml());
    parts.put(
        "ppt/slideLayouts/slideLayout1.xml",
        Some(&format!("{PML}.slideLayout+xml")),
        fixed::layout(),
    );
    let mut layout = Rels::default();
    layout.office("slideMaster", "../slideMasters/slideMaster1.xml");
    parts.put("ppt/slideLayouts/_rels/slideLayout1.xml.rels", None, layout.xml());
    parts.put("ppt/theme/theme1.xml", Some(THEME), fixed::theme("Blank"));
    if has_notes {
        parts.put(
            "ppt/notesMasters/notesMaster1.xml",
            Some(&format!("{PML}.notesMaster+xml")),
            fixed::notes_master(),
        );
        let mut notes = Rels::default();
        notes.office("theme", "../theme/theme2.xml");
        parts.put("ppt/notesMasters/_rels/notesMaster1.xml.rels", None, notes.xml());
        parts.put("ppt/theme/theme2.xml", Some(THEME), fixed::theme("Notes"));
    }
    let app = "application/vnd.openxmlformats-officedocument.extended-properties+xml";
    parts.put("docProps/app.xml", Some(app), fixed::app(deck.slides.len()));
    let core = "application/vnd.openxmlformats-package.core-properties+xml";
    parts.put(
        "docProps/core.xml",
        Some(core),
        fixed::core(deck.title.as_deref()),
    );
    let mut root = Rels::default();
    root.office("officeDocument", "ppt/presentation.xml");
    root.add(
        "http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties",
        "docProps/core.xml",
        false,
    );
    root.office("extended-properties", "docProps/app.xml");
    parts.put("_rels/.rels", None, root.xml());
}

fn content_types(parts: &Parts, media: &MediaStore) -> String {
    let mut out = format!(
        "{HEAD}<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">\
         <Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>\
         <Default Extension=\"xml\" ContentType=\"application/xml\"/>"
    );
    for (ext, ct) in &media.types {
        let _ = write!(out, "<Default Extension=\"{ext}\" ContentType=\"{ct}\"/>");
    }
    for (name, ct) in &parts.overrides {
        let _ = write!(
            out,
            "<Override PartName=\"{}\" ContentType=\"{}\"/>",
            esc(name),
            esc(ct)
        );
    }
    out + "</Types>"
}

fn write_zip<W: Write + Seek>(out: W, parts: &Parts, media: &MediaStore) -> Result<(), Error> {
    let io = |e: zip::result::ZipError| Error::Io(std::io::Error::other(e));
    let mut zip = zip::ZipWriter::new(out);
    let deflated =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    // Pictures and movies are compressed already.
    let stored = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    zip.start_file("[Content_Types].xml", deflated).map_err(io)?;
    zip.write_all(content_types(parts, media).as_bytes())?;
    for (name, body) in &parts.list {
        zip.start_file(name.as_str(), deflated).map_err(io)?;
        zip.write_all(body)?;
    }
    for (name, bytes) in &media.parts {
        zip.start_file(format!("ppt/media/{name}"), stored).map_err(io)?;
        zip.write_all(bytes)?;
    }
    zip.finish().map_err(io)?;
    Ok(())
}

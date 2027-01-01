//! Slide parts and their notes pages.

use crate::write::fixed::{notes_slide, EMPTY_TREE};
use crate::write::objects::{movie, picture, shape};
use crate::write::paint::fill;
use crate::write::rels::{MediaStore, PartContext, Rels};
use crate::write::xml::{HEAD, NS};
use crate::{Item, Slide};

/// Slide `n` (from 1) and, when it has notes, its notes page: (part name, body) pairs.
pub(crate) fn slide_parts(
    slide: &Slide,
    n: usize,
    size: (i64, i64),
    media: &mut MediaStore,
) -> Vec<(String, String)> {
    let mut cx = PartContext {
        media,
        rels: Rels::default(),
    };
    cx.rels.office("slideLayout", "../slideLayouts/slideLayout1.xml");
    let background = slide
        .background
        .as_ref()
        .map(|f| {
            format!(
                "<p:bg><p:bgPr>{}<a:effectLst/></p:bgPr></p:bg>",
                fill(f, 1.0, &mut cx)
            )
        })
        .unwrap_or_default();
    let mut tree = String::from(EMPTY_TREE);
    for (k, item) in slide.items.iter().enumerate() {
        let id = u32::try_from(k).unwrap_or(u32::MAX - 2).saturating_add(2);
        tree += &match item {
            Item::Shape(s) => shape(s, id, &mut cx),
            Item::Picture(p) => picture(p, id, &mut cx),
            Item::Table(t) => crate::write::table::table(t, id, &mut cx),
            Item::Movie(m) => movie(m, id, &mut cx),
        };
    }
    let mut parts = Vec::new();
    if let Some(notes) = &slide.notes {
        let page = format!("ppt/notesSlides/notesSlide{n}.xml");
        cx.rels
            .office("notesSlide", &format!("../notesSlides/notesSlide{n}.xml"));
        let mut back = Rels::default();
        back.office("notesMaster", "../notesMasters/notesMaster1.xml");
        back.office("slide", &format!("../slides/slide{n}.xml"));
        parts.push((page, notes_slide(notes, size.0, size.1)));
        parts.push((
            format!("ppt/notesSlides/_rels/notesSlide{n}.xml.rels"),
            back.xml(),
        ));
    }
    let show = if slide.hidden { " show=\"0\"" } else { "" };
    let xml = format!(
        "{HEAD}<p:sld {NS}{show}><p:cSld>{background}<p:spTree>{tree}</p:spTree></p:cSld>\
         <p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr></p:sld>"
    );
    parts.insert(0, (format!("ppt/slides/slide{n}.xml"), xml));
    parts.insert(1, (format!("ppt/slides/_rels/slide{n}.xml.rels"), cx.rels.xml()));
    parts
}

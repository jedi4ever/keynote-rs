//! Slides of Keynote 1 to 5 files (facts: `docs/format/apxl.md`).

use iwork_core::Limits;

use crate::apxl_masters::Masters;
use crate::apxl_text::{content_block, notes_paragraphs, storage_blocks, storage_blocks_all, NOT_SLIDE_TEXT};
use crate::xml_tree::{self, Element};
use crate::{apxl_tables, Comment, KeynoteError, Master, Slide, SlideRef, Table, TextBlock};

/// Slides are the `slide` children of `slide-list`, in order; masters come with them.
pub(crate) fn slides(xml: &[u8], limits: &Limits) -> Result<(Vec<Slide>, Vec<Master>), KeynoteError> {
    let root = xml_tree::parse(xml)?;
    let masters = Masters::read(&root);
    let Some(list) = root.find("slide-list") else {
        return Ok((Vec::new(), masters.list));
    };
    let mut slides = Vec::new();
    for (index, slide) in list.elements().filter(|e| e.name == "slide").enumerate() {
        slides.push(read_slide(index, slide, &masters, limits)?);
    }
    Ok((slides, masters.list))
}

fn read_slide(
    index: usize,
    slide: &Element,
    masters: &Masters<'_>,
    limits: &Limits,
) -> Result<Slide, KeynoteError> {
    let mut text = Vec::new();
    let mut tables = Vec::new();
    // Keynote 1 text boxes and shapes live in `drawables`; Keynote 2-5 in page layers.
    if let Some(drawables) = slide.child("drawables") {
        for drawable in drawables
            .elements()
            .filter(|d| !NOT_SLIDE_TEXT.contains(&d.name.as_str()))
        {
            text.extend(
                drawable
                    .elements()
                    .filter(|c| c.name == "content")
                    .map(content_block),
            );
        }
    }
    if let Some(page) = slide.child("page") {
        let mut layers = Vec::new();
        page.find_all("drawables", &mut layers);
        for drawable in layers.into_iter().flat_map(Element::elements) {
            text.extend(drawable_blocks(slide, drawable));
            collect_tables(drawable, limits, &mut tables)?;
        }
    }
    if let Some(bullets) = slide.child("bullets") {
        for bullet in bullets.elements() {
            match bullet.name.as_str() {
                "bullet" => text.extend(bullet.child("content").map(content_block)),
                "headline" => text.extend(storage_blocks(bullet)),
                _ => {}
            }
        }
    }
    let notes = slide.child("notes").map(notes_paragraphs).unwrap_or_default();
    text.retain(|block| !block.is_empty());
    let comments = comments(slide);
    Ok(Slide {
        reference: SlideRef::XmlElement(index),
        text,
        notes,
        tables,
        comments,
        master: masters.of(slide),
    })
}

/// Comments are `SFDStickyNoteInfo` (Keynote 3) or `sticky-note` (Keynote 4-5) elements
/// holding a text storage: page drawables first, then the slide's own `sticky-notes` list.
fn comments(slide: &Element) -> Vec<Comment> {
    let mut notes = Vec::new();
    for holder in ["page", "sticky-notes"] {
        if let Some(holder) = slide.child(holder) {
            find_comments(holder, &mut notes);
        }
    }
    let text = |note: &Element| {
        storage_blocks_all(note)
            .into_iter()
            .flat_map(|b| b.paragraphs)
            .collect()
    };
    notes
        .into_iter()
        .map(|note| Comment {
            author: None,
            paragraphs: text(note),
        })
        .collect()
}

fn find_comments<'a>(element: &'a Element, out: &mut Vec<&'a Element>) {
    for child in element.elements() {
        if child.name == "sticky-note" || child.name == "SFDStickyNoteInfo" {
            out.push(child);
        } else {
            find_comments(child, out);
        }
    }
}

/// Tables in a drawable (a table, or a group holding tables), in document order. A table
/// that does not validate is left out; one above the cell limit is an error.
fn collect_tables(drawable: &Element, limits: &Limits, out: &mut Vec<Table>) -> Result<(), KeynoteError> {
    if matches!(drawable.name.as_str(), "tabular-info" | "table-info") {
        out.extend(apxl_tables::read_table(drawable, limits)?);
        return Ok(());
    }
    for child in drawable.elements() {
        collect_tables(child, limits, out)?;
    }
    Ok(())
}

/// A drawable in a page layer: a reference to one of the slide's placeholders
/// (`title-placeholder-ref` -> `title-placeholder` with that `ID`), or an inline object.
fn drawable_blocks(slide: &Element, drawable: &Element) -> Vec<TextBlock> {
    if NOT_SLIDE_TEXT.contains(&drawable.name.as_str()) {
        return Vec::new();
    }
    if let Some(kind) = drawable
        .name
        .strip_suffix("-ref")
        .filter(|k| k.ends_with("-placeholder"))
    {
        let target = drawable.attribute("IDREF");
        let placeholder = slide
            .elements()
            .find(|e| e.name == kind && e.attribute("ID") == target);
        return placeholder.map(storage_blocks).unwrap_or_default();
    }
    storage_blocks(drawable)
}

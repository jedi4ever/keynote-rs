//! Slides of Keynote 1 to 5 files (facts: `docs/format/apxl.md`).

use crate::xml_tree::{self, Element};
use crate::{KeynoteError, Slide, SlideRef, TextBlock};

/// Elements whose text is not slide text: tables (read later), comments (Keynote 3 stores
/// them as `SFDStickyNoteInfo` drawables), plug-in data (Keynote 1 tables).
const SKIPPED: [&str; 8] = [
    "tabular-info",
    "table-info",
    "sticky-notes",
    "sticky-note",
    "SFDStickyNoteInfo",
    "plugin",
    "plugin-data",
    "notes",
];

/// Slides are the `slide` children of `slide-list`, in order.
pub(crate) fn slides(xml: &[u8]) -> Result<Vec<Slide>, KeynoteError> {
    let root = xml_tree::parse(xml)?;
    let Some(list) = root.find("slide-list") else {
        return Ok(Vec::new());
    };
    let slides = list.elements().filter(|e| e.name == "slide");
    Ok(slides
        .enumerate()
        .map(|(index, slide)| read_slide(index, slide))
        .collect())
}

fn read_slide(index: usize, slide: &Element) -> Slide {
    let mut text = Vec::new();
    // Keynote 1 text boxes and shapes live in `drawables`; Keynote 2-5 in page layers.
    if let Some(drawables) = slide.child("drawables") {
        for drawable in drawables
            .elements()
            .filter(|d| !SKIPPED.contains(&d.name.as_str()))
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
    Slide {
        reference: SlideRef::XmlElement(index),
        text,
        notes,
    }
}

/// A drawable in a page layer: a reference to one of the slide's placeholders
/// (`title-placeholder-ref` -> `title-placeholder` with that `ID`), or an inline object.
fn drawable_blocks(slide: &Element, drawable: &Element) -> Vec<TextBlock> {
    if SKIPPED.contains(&drawable.name.as_str()) {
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

/// One block per `text-storage` below `element`, skipping tables and comments.
fn storage_blocks(element: &Element) -> Vec<TextBlock> {
    let mut storages = Vec::new();
    collect_storages(element, &mut storages);
    storages.into_iter().map(storage_block).collect()
}

fn collect_storages<'a>(element: &'a Element, out: &mut Vec<&'a Element>) {
    for child in element.elements() {
        if child.name == "text-storage" {
            out.push(child);
        } else if !SKIPPED.contains(&child.name.as_str()) {
            collect_storages(child, out);
        }
    }
}

fn storage_block(storage: &Element) -> TextBlock {
    let mut paragraphs = Vec::new();
    if let Some(body) = storage.child("text-body") {
        body.find_all("p", &mut paragraphs);
    }
    let split = paragraphs.into_iter().flat_map(|p| {
        paragraph_text(p)
            .split('\u{2029}')
            .map(str::to_owned)
            .collect::<Vec<_>>()
    });
    TextBlock::from_paragraphs(split)
}

/// Paragraph text: character data, `tab` as a tab, `lnbr`/`crbr` as a line break (U+2028),
/// `br` as a paragraph break (U+2029; it usually ends the `p`, libetonyek output agrees).
/// Character data is kept as is, including indentation whitespace between elements.
fn paragraph_text(element: &Element) -> String {
    let mut out = String::new();
    for node in &element.children {
        match node {
            xml_tree::Node::Text(text) => out.push_str(text),
            xml_tree::Node::Element(child) => match child.name.as_str() {
                "tab" => out.push('\t'),
                "lnbr" | "crbr" => out.push('\u{2028}'),
                "br" => out.push('\u{2029}'),
                _ => out.push_str(&paragraph_text(child)),
            },
        }
    }
    out
}

fn content_block(content: &Element) -> TextBlock {
    TextBlock::from_stored_text(&content.text())
}

fn notes_paragraphs(notes: &Element) -> Vec<String> {
    let mut blocks = storage_blocks(notes);
    blocks.extend(
        notes
            .elements()
            .filter(|c| c.name == "content")
            .map(content_block),
    );
    blocks.into_iter().flat_map(|b| b.paragraphs).collect()
}

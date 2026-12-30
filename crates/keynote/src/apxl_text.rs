//! Text storages of Keynote 2 to 5 XML (`sf:text-storage`, `sf:p`, ...).

use crate::xml_tree::{self, Element};
use crate::TextBlock;

/// Elements whose text is not slide text: tables (read as tables), comments (Keynote 3
/// stores them as `SFDStickyNoteInfo` drawables), plug-in data (Keynote 1 tables), notes.
pub(crate) const NOT_SLIDE_TEXT: [&str; 8] = [
    "tabular-info",
    "table-info",
    "sticky-notes",
    "sticky-note",
    "SFDStickyNoteInfo",
    "plugin",
    "plugin-data",
    "notes",
];

/// One block per `text-storage` below `element`, skipping tables and comments.
pub(crate) fn storage_blocks(element: &Element) -> Vec<TextBlock> {
    let mut storages = Vec::new();
    collect_storages(element, &mut storages);
    storages.into_iter().map(storage_block).collect()
}

/// One block per `text-storage` below `element`, including ones inside comments.
pub(crate) fn storage_blocks_all(element: &Element) -> Vec<TextBlock> {
    let mut storages = Vec::new();
    element.find_all("text-storage", &mut storages);
    storages.into_iter().map(storage_block).collect()
}

fn collect_storages<'a>(element: &'a Element, out: &mut Vec<&'a Element>) {
    for child in element.elements() {
        if child.name == "text-storage" {
            out.push(child);
        } else if !NOT_SLIDE_TEXT.contains(&child.name.as_str()) {
            collect_storages(child, out);
        }
    }
}

pub(crate) fn storage_block(storage: &Element) -> TextBlock {
    TextBlock::from_paragraphs(body_paragraphs(storage))
}

/// The paragraphs of the `text-body` child of `owner` (a text storage, or a table cell's
/// `cell-storage` / `so`), split at paragraph breaks; empty paragraphs are dropped (a
/// closing `br` would otherwise leave one).
pub(crate) fn body_paragraphs(owner: &Element) -> Vec<String> {
    let mut paragraphs = Vec::new();
    if let Some(body) = owner.child("text-body") {
        body.find_all("p", &mut paragraphs);
    }
    let mut out = Vec::new();
    for paragraph in paragraphs {
        let text = paragraph_text(paragraph);
        out.extend(
            text.split('\u{2029}')
                .filter(|p| !p.trim().is_empty())
                .map(str::to_owned),
        );
    }
    out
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

/// A Keynote 1 `content` element.
pub(crate) fn content_block(content: &Element) -> TextBlock {
    TextBlock::from_stored_text(&content.text())
}

/// Speaker notes: a text storage (Keynote 2-5) or `content` (Keynote 1).
pub(crate) fn notes_paragraphs(notes: &Element) -> Vec<String> {
    let mut blocks = storage_blocks(notes);
    blocks.extend(
        notes
            .elements()
            .filter(|c| c.name == "content")
            .map(content_block),
    );
    blocks.into_iter().flat_map(|b| b.paragraphs).collect()
}

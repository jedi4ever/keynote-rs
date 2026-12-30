//! Text storages of Keynote 2 to 5 XML (`sf:text-storage`, `sf:p`, ...).

use crate::apxl_styled_text::styled_paragraphs;
use crate::apxl_styles::Styles;
use crate::xml_tree::Element;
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
pub(crate) fn storage_blocks<'a>(element: &'a Element, styles: Option<&Styles<'a>>) -> Vec<TextBlock> {
    let mut storages = Vec::new();
    collect_storages(element, &mut storages);
    storages.into_iter().map(|s| storage_block(s, styles)).collect()
}

/// One block per `text-storage` below `element`, including ones inside comments.
pub(crate) fn storage_blocks_all(element: &Element) -> Vec<TextBlock> {
    let mut storages = Vec::new();
    element.find_all("text-storage", &mut storages);
    storages.into_iter().map(|s| storage_block(s, None)).collect()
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

/// A text storage as one block, styled when `styles` is given.
pub(crate) fn storage_block<'a>(storage: &'a Element, styles: Option<&Styles<'a>>) -> TextBlock {
    TextBlock::from_styled(styled_paragraphs(storage, styles))
}

/// The plain paragraphs of the `text-body` child of `owner` (a text storage, or a table
/// cell's `cell-storage` / `so`), split at paragraph breaks; empty paragraphs are dropped.
pub(crate) fn body_paragraphs(owner: &Element) -> Vec<String> {
    let paragraphs = styled_paragraphs(owner, None).into_iter().map(|p| p.text());
    paragraphs.filter(|p| !p.trim().is_empty()).collect()
}

/// A Keynote 1 `content` element.
pub(crate) fn content_block(content: &Element) -> TextBlock {
    TextBlock::from_stored_text(&content.text())
}

/// Speaker notes: a text storage (Keynote 2-5) or `content` (Keynote 1).
pub(crate) fn notes_paragraphs(notes: &Element) -> Vec<String> {
    let mut blocks = storage_blocks(notes, None);
    blocks.extend(
        notes
            .elements()
            .filter(|c| c.name == "content")
            .map(content_block),
    );
    blocks.into_iter().flat_map(|b| b.paragraphs).collect()
}

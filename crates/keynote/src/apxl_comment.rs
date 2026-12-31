//! Keynote 3-5 comments (facts: `docs/format/apxl.md`, "Comments"; ADR 0043).

use crate::apxl_drawables::Context;
use crate::apxl_text::storage_blocks_all;
use crate::xml_tree::Element;
use crate::{Comment, Fill};

/// Comments are `SFDStickyNoteInfo` (Keynote 3) or `sticky-note` (Keynote 4-5) elements
/// holding a text storage: page drawables first, then the slide's own `sticky-notes` list.
/// Each is a free note with its own `sf:geometry` and a graphic style whose fill is the
/// note's colour. Author and time are typed into the text by Keynote 4-5, not stored.
pub(crate) fn comments(context: &Context<'_, '_>) -> Vec<Comment> {
    let mut notes = Vec::new();
    for holder in ["page", "sticky-notes"] {
        if let Some(holder) = context.slide.child(holder) {
            find_comments(holder, &mut notes);
        }
    }
    notes.into_iter().map(|note| comment(context, note)).collect()
}

fn comment(context: &Context<'_, '_>, note: &Element) -> Comment {
    let paragraphs = storage_blocks_all(note)
        .into_iter()
        .flat_map(|b| b.paragraphs)
        .collect();
    let color = match crate::apxl_shape_style::paint(context, note).fill {
        Some(Fill::Color(color)) => Some(color),
        _ => None,
    };
    Comment {
        paragraphs,
        color,
        frame: crate::apxl_geometry::own_frame(note, context.ids),
        ..Comment::default()
    }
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

//! The title and body text of Keynote 1-3 slides, stored as a bullet outline: Keynote 1
//! `bullets/bullet level=N/content`, Keynote 2-3 `bullets/headline depth=N` text storages.
//! Level / depth 0 is the title, deeper levels the body.

use crate::apxl_drawables::Context;
use crate::apxl_geometry::attribute_frame;
use crate::apxl_text::{content_block, storage_blocks};
use crate::xml_tree::Element;
use crate::TextBlock;

/// The title block, then the body block (empty ones dropped by the caller).
pub(crate) fn bullet_blocks(context: &Context<'_, '_>, bullets: &Element) -> [TextBlock; 2] {
    let mut title = Vec::new();
    let mut body = Vec::new();
    for bullet in bullets.elements() {
        let (depth, paragraphs) = match bullet.name.as_str() {
            "bullet" => (
                bullet.attribute("level"),
                bullet.child("content").map(content_block),
            ),
            "headline" => (
                bullet.attribute("depth"),
                Some(merge(storage_blocks(bullet, Some(context.styles)))),
            ),
            _ => continue,
        };
        let target = if depth == Some("0") { &mut title } else { &mut body };
        target.extend(paragraphs.into_iter().flat_map(|b| b.styled));
    }
    let keynote_1 = bullets.elements().any(|b| b.name == "bullet");
    let frame = |kind_1: &str, kind_2: &str| {
        if keynote_1 {
            keynote_1_frame(context, kind_1)
        } else {
            context.placeholder_frame(kind_2)
        }
    };
    [
        TextBlock {
            title: true,
            ..TextBlock::from_styled(title).at(frame("title", "title-placeholder"))
        },
        TextBlock::from_styled(body).at(frame("body", "body-placeholder")),
    ]
}

fn merge(blocks: Vec<TextBlock>) -> TextBlock {
    TextBlock::from_styled(blocks.into_iter().flat_map(|b| b.styled).collect())
}

/// Keynote 1: the slide's `drawables/title` (or `body`) frame, else the master's.
fn keynote_1_frame(context: &Context<'_, '_>, kind: &str) -> Option<crate::Frame> {
    let on = |holder: &Element| holder.child("drawables")?.child(kind).and_then(attribute_frame);
    on(context.slide).or_else(|| context.master.and_then(on))
}

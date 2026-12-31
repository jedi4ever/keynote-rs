//! The title and body text of Keynote 2-3 slides, stored as a bullet outline:
//! `bullets/headline depth=N` text storages. Depth 0 is the title, deeper levels the body.
//! (Keynote 1's `bullets/bullet level=N` outline is read in `apxl1_outline`.)

use crate::apxl_drawables::Context;
use crate::apxl_text::storage_blocks;
use crate::xml_tree::Element;
use crate::TextBlock;

/// The title block, then the body block (empty ones dropped by the caller).
pub(crate) fn bullet_blocks(context: &Context<'_, '_>, bullets: &Element) -> [TextBlock; 2] {
    let mut title = Vec::new();
    let mut body = Vec::new();
    for bullet in bullets.elements().filter(|b| b.name == "headline") {
        let paragraphs = merge(storage_blocks(bullet, Some(context.styles)));
        let target = if bullet.attribute("depth") == Some("0") {
            &mut title
        } else {
            &mut body
        };
        target.extend(paragraphs.styled);
    }
    [
        TextBlock {
            title: true,
            layout: context.placeholder_layout("title-placeholder"),
            ..TextBlock::from_styled(title).at(context.placeholder_frame("title-placeholder"))
        },
        TextBlock {
            layout: context.placeholder_layout("body-placeholder"),
            ..TextBlock::from_styled(body).at(context.placeholder_frame("body-placeholder"))
        },
    ]
}

fn merge(blocks: Vec<TextBlock>) -> TextBlock {
    TextBlock::from_styled(blocks.into_iter().flat_map(|b| b.styled).collect())
}

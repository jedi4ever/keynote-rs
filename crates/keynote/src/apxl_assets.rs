//! Keynote 2-5 picture fills whose data is not in the package. Keynote 5 themes name their
//! pictures under `Shared/` (assets of the Keynote application, not stored in the file);
//! Keynote 2-4 copy them into `theme-files/` (facts: `docs/format/apxl.md`, "Themes and
//! masters").

use crate::deck_parts::DeckParts;
use crate::{Fill, Layer, Master, Shape};

/// The slides of Keynote 1-5 XML, with pictures checked against the package (`has`).
pub(crate) fn slides(
    xml: &[u8],
    limits: &crate::Limits,
    has: &dyn Fn(&str) -> bool,
) -> Result<DeckParts, crate::KeynoteError> {
    let mut parts = crate::apxl_slides::slides(xml, limits)?;
    drop_missing_pictures(&mut parts, has);
    Ok(parts)
}

/// A slide background whose picture is missing is the theme picture's measured stand-in
/// (`theme_assets`), else unknown (`None`: the slide shows white);
/// a shape fill keeps its kind without a picture (drawn as a stand-in grey); a master
/// picture is left out.
fn drop_missing_pictures(parts: &mut DeckParts, has: &dyn Fn(&str) -> bool) {
    let missing = |fill: &Option<Fill>| matches!(fill, Some(Fill::Image { entry: Some(e), .. }) if !has(e));
    for slide in &mut parts.slides {
        if missing(&slide.background) {
            slide.background = match &slide.background {
                Some(Fill::Image { entry: Some(e), .. }) => crate::theme_assets::stand_in(e),
                _ => None,
            };
        }
        clear_shapes(&mut slide.shapes, has);
        name_missing_labels(&mut slide.text, has);
    }
    for master in &mut parts.masters {
        clear_shapes(&mut master.shapes, has);
        drop_master_media(master, has);
        name_missing_labels(&mut master.text, has);
    }
}

/// A picture label whose file is not in the package keeps its path as the name of a
/// picture of Keynote's theme (`label_asset`, ADR 0047).
fn name_missing_labels(blocks: &mut [crate::TextBlock], has: &dyn Fn(&str) -> bool) {
    for paragraph in blocks.iter_mut().flat_map(|b| b.styled.iter_mut()) {
        if let Some(crate::ListLabel::Image(entry)) = &mut paragraph.label {
            if entry.as_deref().is_some_and(|e| !has(e)) {
                paragraph.label_asset = entry.take();
            }
        }
    }
}

/// Master pictures whose data is missing are left out (nothing to draw on every slide).
fn drop_master_media(master: &mut Master, has: &dyn Fn(&str) -> bool) {
    let keep: Vec<bool> = master
        .media
        .iter()
        .map(|m| m.entry.as_deref().is_none_or(has))
        .collect();
    let mut new_index = Vec::with_capacity(keep.len());
    let mut next = 0;
    for kept in &keep {
        new_index.push(next);
        next += usize::from(*kept);
    }
    master
        .order
        .retain(|layer| !matches!(layer, Layer::Media(i) if !keep.get(*i).copied().unwrap_or(false)));
    for layer in &mut master.order {
        if let Layer::Media(i) = layer {
            *i = new_index.get(*i).copied().unwrap_or(*i);
        }
    }
    let mut kept = keep.iter();
    master.media.retain(|_| kept.next().copied().unwrap_or(false));
}

fn clear_shapes(shapes: &mut [Shape], has: &dyn Fn(&str) -> bool) {
    for shape in shapes {
        if let Some(Fill::Image { entry, .. }) = &mut shape.fill {
            if entry.as_deref().is_some_and(|e| !has(e)) {
                *entry = None;
            }
        }
    }
}

//! Text and tables of Keynote 2-5 page drawables, with their frames.

use iwork_core::Limits;

use crate::apxl_geometry::{own_frame, style_frame, Ids};
use crate::apxl_styles::Styles;
use crate::apxl_text::{storage_block, NOT_SLIDE_TEXT};
use crate::xml_tree::Element;
use crate::{apxl_tables, Frame, KeynoteError, Table, TextBlock};

/// What a slide's drawables are read against.
pub(crate) struct Context<'a, 'i> {
    pub slide: &'a Element,
    pub master: Option<&'a Element>,
    pub ids: &'i Ids<'a>,
    pub styles: &'i Styles<'a>,
    /// Keynote 3 onwards position group children relative to the group; Keynote 2
    /// (file version 2004102100) in slide coordinates.
    pub relative_groups: bool,
    pub limits: &'i Limits,
}

impl Context<'_, '_> {
    /// The frame of a placeholder kind (`title-placeholder`, ...): placeholder styles
    /// first (slide, then master), then own geometry (slide, then master). Keynote 2-4
    /// slides store a dummy 100 x 100 geometry at the origin on their placeholders.
    pub(crate) fn placeholder_frame(&self, kind: &str) -> Option<Frame> {
        let slide = placeholder(self.slide, kind);
        let master = self.master.and_then(|m| placeholder(m, kind));
        let style = |p: Option<&Element>| style_frame(p?, self.ids);
        let own = |p: Option<&Element>| own_frame(p?, self.ids);
        style(slide)
            .or_else(|| style(master))
            .or_else(|| own(slide))
            .or_else(|| own(master))
    }

    /// A drawable in a page layer: a reference to one of the slide's placeholders
    /// (`title-placeholder-ref` -> `title-placeholder` with that `ID`), or an inline object.
    pub(crate) fn drawable_blocks(&self, drawable: &Element) -> Vec<TextBlock> {
        if NOT_SLIDE_TEXT.contains(&drawable.name.as_str()) {
            return Vec::new();
        }
        if let Some(kind) = drawable
            .name
            .strip_suffix("-ref")
            .filter(|k| k.ends_with("-placeholder"))
        {
            let target = drawable.attribute("IDREF");
            let Some(placeholder) = self
                .slide
                .elements()
                .find(|e| e.name == kind && e.attribute("ID") == target)
            else {
                return Vec::new();
            };
            let frame = self.placeholder_frame(kind);
            let mut blocks = Vec::new();
            framed_storages(placeholder, self, frame, &mut blocks);
            for block in &mut blocks {
                block.title = kind == "title-placeholder";
            }
            return blocks;
        }
        let mut blocks = Vec::new();
        framed_storages(drawable, self, own_frame(drawable, self.ids), &mut blocks);
        let opacity = crate::apxl_style_props::drawable_opacity(self.styles, drawable);
        for block in &mut blocks {
            block.opacity = block.opacity.or(opacity);
        }
        blocks
    }

    /// Tables in a drawable (a table, or a group holding tables), in document order. A
    /// table that does not validate is left out; one above the cell limit is an error.
    pub(crate) fn collect_tables(
        &self,
        drawable: &Element,
        out: &mut Vec<Table>,
    ) -> Result<(), KeynoteError> {
        if matches!(drawable.name.as_str(), "tabular-info" | "table-info") {
            let frame = own_frame(drawable, self.ids);
            let table = apxl_tables::read_table(drawable, self.limits)?;
            out.extend(table.map(|t| Table { frame, ..t }));
            return Ok(());
        }
        for child in drawable.elements() {
            self.collect_tables(child, out)?;
        }
        Ok(())
    }
}

/// One block per `text-storage` below `element`, each framed by its nearest enclosing
/// element with a geometry (a shape inside a group gets the shape's frame).
fn framed_storages<'a>(
    element: &'a Element,
    context: &Context<'a, '_>,
    frame: Option<Frame>,
    out: &mut Vec<TextBlock>,
) {
    for child in element.elements() {
        if child.name == "text-storage" {
            out.push(storage_block(child, Some(context.styles)).at(frame));
        } else if !NOT_SLIDE_TEXT.contains(&child.name.as_str()) {
            framed_storages(child, context, own_frame(child, context.ids).or(frame), out);
        }
    }
}

fn placeholder<'a>(holder: &'a Element, kind: &str) -> Option<&'a Element> {
    holder.elements().find(|e| e.name == kind)
}

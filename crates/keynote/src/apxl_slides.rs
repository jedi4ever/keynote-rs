//! Slides of Keynote 1 to 5 files (facts: `docs/format/apxl.md`).

use iwork_core::Limits;

use crate::apxl_bullets::bullet_blocks;
use crate::apxl_drawables::Context;
use crate::apxl_geometry::{attribute_frame, Ids};
use crate::apxl_masters::Masters;
use crate::apxl_media::collect_media;
use crate::apxl_styles::Styles;
use crate::apxl_text::{content_block, notes_paragraphs, storage_blocks_all, NOT_SLIDE_TEXT};
use crate::deck_parts::DeckParts;
use crate::xml_tree::{self, Element};
use crate::{Comment, KeynoteError, Layer, Size, Slide, SlideRef};

/// Slides are the `slide` children of `slide-list`, in order; masters and the slide size
/// come with them (Keynote 1: `theme slide-size="W H"`; Keynote 2-5: the root's `size`).
pub(crate) fn slides(xml: &[u8], limits: &Limits) -> Result<DeckParts, KeynoteError> {
    let root = xml_tree::parse(xml)?;
    let ids = Ids::build(&root);
    let styles = Styles::build(&root);
    let version = root.attribute("version").and_then(|v| v.parse::<u64>().ok());
    let relative_groups = version.is_none_or(|v| v >= 2_005_000_000);
    let masters = Masters::read(&root);
    let size = |s: &Element| Size::checked(s.attribute("w")?.parse().ok()?, s.attribute("h")?.parse().ok()?);
    let slide_size = root.child("size").and_then(size).or_else(|| {
        let theme = root.find("theme")?;
        Size::parse_pair(theme.attribute("slide-size")?)
    });
    let mut slides = Vec::new();
    if let Some(list) = root.find("slide-list") {
        for (index, slide) in list.elements().filter(|e| e.name == "slide").enumerate() {
            let master = masters.of(slide);
            let context = Context {
                slide,
                master: master.and_then(|m| masters.element(m)),
                ids: &ids,
                styles: &styles,
                relative_groups,
                limits,
            };
            slides.push(read_slide(index, &context, master)?);
        }
    }
    Ok(DeckParts {
        slides,
        masters: masters.list,
        slide_size,
    })
}

fn read_slide(index: usize, context: &Context<'_, '_>, master: Option<usize>) -> Result<Slide, KeynoteError> {
    let slide = context.slide;
    let mut text = Vec::new();
    let mut tables = Vec::new();
    let mut media = Vec::new();
    let mut shapes = Vec::new();
    let mut charts = Vec::new();
    // Keynote 1 text boxes and shapes live in `drawables`, framed by their attributes.
    if let Some(drawables) = slide.child("drawables") {
        for drawable in drawables
            .elements()
            .filter(|d| !NOT_SLIDE_TEXT.contains(&d.name.as_str()))
        {
            let frame = attribute_frame(drawable);
            let blocks = drawable
                .elements()
                .filter(|c| c.name == "content")
                .map(content_block);
            text.extend(blocks.map(|b| b.at(frame)));
        }
    }
    if let Some(bullets) = slide.child("bullets") {
        text.extend(bullet_blocks(context, bullets));
    }
    text.retain(|block| !block.is_empty());
    // Keynote 2-5 objects live in the page layers; builds name them by ID.
    let mut drawn = Vec::new();
    if let Some(page) = slide.child("page") {
        let mut layers = Vec::new();
        page.find_all("drawables", &mut layers);
        for drawable in layers.into_iter().flat_map(Element::elements) {
            let before = (shapes.len(), media.len(), text.len(), tables.len());
            text.extend(
                context
                    .drawable_blocks(drawable)
                    .into_iter()
                    .filter(|b| !b.is_empty()),
            );
            context.collect_tables(drawable, &mut tables)?;
            collect_media(context, drawable, &mut media);
            crate::apxl_shape::collect_shapes(context, drawable, &mut shapes);
            crate::apxl_chart::collect_charts(context, drawable, &mut charts);
            let names = ["ID", "IDREF"]
                .iter()
                .filter_map(|a| drawable.attribute(a))
                .collect();
            let made = (before.0..shapes.len())
                .map(Layer::Shape)
                .chain((before.1..media.len()).map(Layer::Media));
            let made = made
                .chain((before.2..text.len()).map(Layer::Text))
                .chain((before.3..tables.len()).map(Layer::Table));
            drawn.push((names, made.collect()));
        }
    }
    let notes = slide.child("notes").map(notes_paragraphs).unwrap_or_default();
    Ok(Slide {
        reference: SlideRef::XmlElement(index),
        text,
        notes,
        tables,
        media,
        shapes,
        order: Vec::new(),
        charts,
        background: None,
        comments: comments(slide),
        master,
        skipped: false,
        // `key:thumbnails/key:binary/sf:data sf:path` (Keynote 2-5).
        thumbnail: slide
            .child("thumbnails")
            .and_then(|t| crate::apxl_media::data_path(t, context.ids)),
        transition: crate::apxl_animation::transition(slide, context.master),
        builds: crate::apxl_animation::builds(slide, context.ids, &drawn),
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

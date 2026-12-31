//! Slides of Keynote 1 to 5 files (facts: `docs/format/apxl.md`).

use iwork_core::Limits;

use crate::apxl1_slide::Keynote1;
use crate::apxl_bullets::bullet_blocks;
use crate::apxl_drawables::Context;
use crate::apxl_geometry::Ids;
use crate::apxl_masters::Masters;
use crate::apxl_page::PageContent;
use crate::apxl_styles::Styles;
use crate::apxl_text::{notes_paragraphs, storage_blocks_all};
use crate::deck_parts::DeckParts;
use crate::xml_tree::{self, Element};
use crate::{Comment, KeynoteError, Size, Slide, SlideRef};

/// Slides are the `slide` children of `slide-list`, in order; masters and the slide size
/// come with them (Keynote 1: `theme slide-size="W H"`; Keynote 2-5: the root's `size`).
pub(crate) fn slides(xml: &[u8], limits: &Limits) -> Result<DeckParts, KeynoteError> {
    let root = xml_tree::parse(xml)?;
    let ids = Ids::build(&root);
    let styles = Styles::build(&root);
    let version = root.attribute("version").and_then(|v| v.parse::<u64>().ok());
    let relative_groups = version.is_none_or(|v| v >= 2_005_000_000);
    let mut masters = Masters::read(&root);
    let size = |s: &Element| Size::checked(s.attribute("w")?.parse().ok()?, s.attribute("h")?.parse().ok()?);
    let slide_size = root.child("size").and_then(size).or_else(|| {
        let theme = root.find("theme")?;
        Size::parse_pair(theme.attribute("slide-size")?)
    });
    masters.read_content(&Context {
        slide: &root,
        master: None,
        ids: &ids,
        styles: &styles,
        relative_groups,
        limits,
    })?;
    let theme = root.child("theme");
    masters.read_keynote_1(theme, limits)?;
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
            slides.push(read_slide(index, &context, master, theme)?);
        }
    }
    Ok(DeckParts {
        slides,
        masters: masters.list,
        slide_size,
    })
}

fn read_slide<'a>(
    index: usize,
    context: &Context<'a, '_>,
    master: Option<usize>,
    theme: Option<&'a Element>,
) -> Result<Slide, KeynoteError> {
    let slide = context.slide;
    if crate::apxl1_slide::is_keynote_1(slide) {
        let k1 = Keynote1 {
            theme,
            master: context.master,
            limits: context.limits,
        };
        return keynote_1_slide(index, &k1, slide, master);
    }
    let mut page_content = PageContent::default();
    if let Some(bullets) = slide.child("bullets") {
        page_content.add_text(bullet_blocks(context, bullets));
    }
    // Keynote 2-5 objects live in the page layers, back to front; builds name them by ID.
    let mut drawn = Vec::new();
    if let Some(page) = slide.child("page") {
        let mut layers = Vec::new();
        page.find_all("drawables", &mut layers);
        for drawable in layers.into_iter().flat_map(Element::elements) {
            let made = page_content.add(context, drawable)?;
            let names = ["ID", "IDREF"]
                .iter()
                .filter_map(|a| drawable.attribute(a))
                .collect();
            drawn.push((names, made));
        }
    }
    let notes = slide.child("notes").map(notes_paragraphs).unwrap_or_default();
    Ok(Slide {
        reference: SlideRef::XmlElement(index),
        text: page_content.text,
        notes,
        tables: page_content.tables,
        media: page_content.media,
        shapes: page_content.shapes,
        order: page_content.order,
        charts: page_content.charts,
        background: crate::apxl_background::background(context),
        comments: comments(slide),
        master,
        skipped: false,
        depth: slide.attribute("depth").and_then(|d| d.parse().ok()).unwrap_or(0),
        // `key:thumbnails/key:binary/sf:data sf:path` (Keynote 2-5).
        thumbnail: slide
            .child("thumbnails")
            .and_then(|t| crate::apxl_media::data_path(t, context.ids)),
        transition: crate::apxl_animation::transition(slide, context.master),
        builds: crate::apxl_animation::builds(slide, context.ids, &drawn),
    })
}

/// A Keynote 1 slide (facts: `docs/format/apxl1.md`).
fn keynote_1_slide<'a>(
    index: usize,
    k1: &Keynote1<'a, '_>,
    slide: &'a Element,
    master: Option<usize>,
) -> Result<Slide, KeynoteError> {
    let content = crate::apxl1_slide::page(k1, slide, true)?;
    Ok(Slide {
        reference: SlideRef::XmlElement(index),
        text: content.text,
        notes: slide.child("notes").map(notes_paragraphs).unwrap_or_default(),
        tables: content.tables,
        media: content.media,
        shapes: content.shapes,
        order: content.order,
        charts: content.charts,
        background: crate::apxl1_slide::background(k1, slide),
        comments: Vec::new(),
        master,
        skipped: false,
        depth: 0,
        // `thumbnails/thumbnail file` (a 60 x 45 TIFF).
        thumbnail: slide
            .child("thumbnails")
            .and_then(|t| t.child("thumbnail")?.attribute("file"))
            .map(str::to_owned),
        transition: None,
        builds: Vec::new(),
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

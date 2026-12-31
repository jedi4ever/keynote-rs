//! The title and body of a Keynote 1 slide (facts: `docs/format/apxl1.md`): the
//! `bullets` outline split at level 0, placed in the slide's `drawables/title` and `body`
//! (or the master's), shown when their `visibility` (or the master's, for
//! `tracks-master`) is `visible`, aligned by `vertical-alignment` the same way.

use crate::apxl1_slide::{layout, Keynote1};
use crate::apxl1_text::bullet_paragraphs;
use crate::apxl_geometry::attribute_frame;
use crate::xml_tree::Element;
use crate::TextBlock;

/// The title block, then the body block; `None` for a hidden one.
pub(crate) fn outline<'a>(k1: &Keynote1<'a, '_>, slide: &'a Element) -> [Option<TextBlock>; 2] {
    let Some(bullets) = slide.child("bullets") else {
        return [None, None];
    };
    let placeholder = |kind: &str| Placeholder {
        own: slide.child("drawables").and_then(|d| d.child(kind)),
        master: k1.master.and_then(|m| m.child("drawables")?.child(kind)),
    };
    let (title, body) = (placeholder("title"), placeholder("body"));
    let indents: Vec<f64> = body
        .attribute("bullet-indentation")
        .map(|list| list.split_whitespace().filter_map(|v| v.parse().ok()).collect())
        .unwrap_or_default();
    let [title_paragraphs, body_paragraphs] = bullet_paragraphs(k1, bullets, &indents);
    let block = |placeholder: &Placeholder<'_>, paragraphs| {
        if placeholder
            .attribute("visibility")
            .is_some_and(|v| v != "visible")
        {
            return None;
        }
        let mut block = TextBlock::from_styled(paragraphs);
        // The spacing is the space between bullets: none above the first.
        if let Some(first) = block.styled.first_mut() {
            first.space_before = None;
        }
        block.frame = placeholder.frame();
        block.layout = layout(placeholder.attribute("vertical-alignment"));
        Some(block)
    };
    let title = block(&title, title_paragraphs).map(|b| TextBlock { title: true, ..b });
    [title, block(&body, body_paragraphs)]
}

/// A slide's title or body element and its master's.
struct Placeholder<'a> {
    own: Option<&'a Element>,
    master: Option<&'a Element>,
}

impl Placeholder<'_> {
    /// The slide's value unless absent or `tracks-master`, else the master's.
    fn attribute(&self, name: &str) -> Option<&str> {
        let own = self
            .own
            .and_then(|e| e.attribute(name))
            .filter(|v| *v != "tracks-master");
        own.or_else(|| self.master?.attribute(name))
    }

    fn frame(&self) -> Option<crate::Frame> {
        self.own
            .and_then(attribute_frame)
            .or_else(|| self.master.and_then(attribute_frame))
    }
}

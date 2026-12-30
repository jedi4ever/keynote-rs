//! Slide list of Keynote 1 to 5 files (facts: `docs/format/apxl.md`).

use quick_xml::events::Event;
use quick_xml::Reader;

use crate::{KeynoteError, SlideRef};

/// Slides are the `slide` elements that are direct children of `slide-list`
/// (`<slide-list><slide>` in Keynote 1, `<key:slide-list><key:slide>` in 2 to 5);
/// master slides live elsewhere. The whole document must be well-formed.
pub(crate) fn slide_list(xml: &[u8]) -> Result<Vec<SlideRef>, KeynoteError> {
    let mut reader = Reader::from_reader(xml);
    let mut path: Vec<Vec<u8>> = Vec::new();
    let mut slides = Vec::new();
    loop {
        let event = reader
            .read_event()
            .map_err(|e| KeynoteError::BadXml(e.to_string()))?;
        match event {
            Event::Start(start) => {
                count_slide(&path, start.local_name().as_ref().as_bytes(), &mut slides);
                path.push(start.local_name().as_ref().as_bytes().to_vec());
            }
            Event::Empty(empty) => count_slide(&path, empty.local_name().as_ref().as_bytes(), &mut slides),
            Event::End(_) => {
                path.pop();
            }
            Event::Eof => break,
            _ => {}
        }
    }
    if !path.is_empty() {
        return Err(KeynoteError::BadXml("document ends inside an element".to_owned()));
    }
    Ok(slides)
}

fn count_slide(path: &[Vec<u8>], name: &[u8], slides: &mut Vec<SlideRef>) {
    if name == b"slide" && path.last().is_some_and(|parent| parent == b"slide-list") {
        slides.push(SlideRef::XmlElement(slides.len()));
    }
}

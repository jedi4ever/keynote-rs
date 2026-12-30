//! Slide text libetonyek produced, read from its committed `.raw` callback trace.

use std::path::Path;

/// One slide of the trace: paragraphs outside notes and comments, and note paragraphs.
#[derive(Default)]
pub(crate) struct OracleSlide {
    pub text: Vec<String>,
    pub notes: Vec<String>,
    /// Paragraphs of each comment.
    pub comments: Vec<Vec<String>>,
    /// The `librevenge:master-page-name` of `startSlide`.
    pub master: Option<String>,
}

#[derive(Clone, Copy, PartialEq)]
enum Part {
    Text,
    Notes,
    Comment,
    Skipped,
}

/// The slides of `<deck>.raw`; `None` when there is no trace.
pub(crate) fn oracle_slides(path: &Path) -> Option<Vec<OracleSlide>> {
    let mut raw = path.as_os_str().to_owned();
    raw.push(".raw");
    let trace = std::fs::read_to_string(raw).ok()?;
    let mut slides = Vec::new();
    let mut slide: Option<OracleSlide> = None;
    let mut part = Part::Text;
    // Open paragraphs and list items; a nested list item opens inside its parent item.
    let mut open: Vec<String> = Vec::new();
    for line in trace.lines() {
        let call = line.trim_start();
        let call = call.strip_prefix("RawPainter::").unwrap_or(call);
        let name = call.split(['(', ' ']).next().unwrap_or("");
        match name {
            "startSlide" => {
                let master = command_master(call);
                slide = Some(OracleSlide {
                    master,
                    ..OracleSlide::default()
                });
            }
            "endSlide" => slides.extend(slide.take()),
            "startNotes" => part = Part::Notes,
            // Tables are compared separately later, so their cell text is left out here.
            "startComment" => {
                if let Some(slide) = slide.as_mut() {
                    slide.comments.push(Vec::new());
                }
                part = Part::Comment;
            }
            "startMasterSlide" | "startTableObject" => part = Part::Skipped,
            "endNotes" | "endComment" | "endMasterSlide" | "endTableObject" => part = Part::Text,
            // List items are paragraphs too (`openListElement` .. `closeListElement`).
            "openParagraph" | "openListElement" => open.push(String::new()),
            "insertText" => {
                let text = call
                    .strip_prefix("insertText(")
                    .and_then(|t| t.strip_suffix(')'))
                    .unwrap_or("");
                current(&mut open).push_str(text);
            }
            "insertTab" => current(&mut open).push('\t'),
            "insertSpace" => current(&mut open).push(' '),
            "insertLineBreak" => current(&mut open).push('\n'),
            "closeParagraph" | "closeListElement" => {
                if let (Some(text), Some(slide)) = (open.pop(), slide.as_mut()) {
                    match part {
                        Part::Text => slide.text.push(text),
                        Part::Notes => slide.notes.push(text),
                        Part::Comment => slide
                            .comments
                            .last_mut()
                            .into_iter()
                            .for_each(|c| c.push(text.clone())),
                        Part::Skipped => {}
                    }
                }
            }
            _ => {}
        }
    }
    Some(slides)
}

fn current(open: &mut Vec<String>) -> &mut String {
    if open.is_empty() {
        open.push(String::new());
    }
    open.last_mut().expect("just pushed")
}

fn command_master(call: &str) -> Option<String> {
    const KEY: &str = "librevenge:master-page-name: ";
    let rest = &call[call.find(KEY)? + KEY.len()..];
    let rest = rest.strip_suffix(')').unwrap_or(rest);
    // Attributes are `, prefix:name: value`; the value ends where the next one starts.
    let mut end = rest.len();
    for (at, _) in rest.match_indices(", ") {
        let next = &rest[at + 2..];
        let key = next.split(": ").next().unwrap_or("");
        let is_attribute = key.contains(':')
            && key
                .chars()
                .all(|c| c.is_ascii_lowercase() || c == ':' || c == '-');
        if is_attribute && next.len() > key.len() {
            end = at;
            break;
        }
    }
    Some(rest[..end].to_owned())
}

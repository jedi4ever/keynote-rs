//! What a document says about itself (ADR 0039; facts: `docs/format/apxl.md`, "Document
//! facts"): Keynote 2-5 `key:metadata` with `key:title`, `key:authors`, `key:keywords` and
//! `key:comment`, each a `key:string sfa:string`. Keynote 1 stores only the application and
//! a time stamp there; no public Keynote 6+ deck stores any of these.

use crate::Generation;

/// The document's title, authors, keywords and comment, as stored.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DocumentInfo {
    /// The title set in the document's properties (not the first slide's title).
    pub title: Option<String>,
    /// The authors, as one text.
    pub authors: Option<String>,
    /// The keywords, as one text (Keynote keeps the commas the user typed).
    pub keywords: Option<String>,
    /// The comment.
    pub comment: Option<String>,
}

impl DocumentInfo {
    /// Whether nothing is stored.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

const OPEN: &[u8] = b"<key:metadata>";
const CLOSE: &[u8] = b"</key:metadata>";

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

/// The facts in a Keynote 2-5 document's `key:metadata`.
fn from_apxl(xml: &[u8]) -> DocumentInfo {
    let Some(start) = find(xml, OPEN) else {
        return DocumentInfo::default();
    };
    let Some(length) = find(&xml[start..], CLOSE) else {
        return DocumentInfo::default();
    };
    let Ok(root) = crate::xml_tree::parse(&xml[start..start + length + CLOSE.len()]) else {
        return DocumentInfo::default();
    };
    let metadata = root.child("metadata").unwrap_or(&root);
    let text = |name: &str| {
        let strings: Vec<&str> = metadata
            .child(name)?
            .elements()
            .filter_map(|s| s.attribute("string"))
            .filter(|s| !s.trim().is_empty())
            .collect();
        (!strings.is_empty()).then(|| strings.join(", "))
    };
    DocumentInfo {
        title: text("title"),
        authors: text("authors"),
        keywords: text("keywords"),
        comment: text("comment"),
    }
}

/// The facts of a deck of `generation` whose XML is `apxl` (read once, when it is opened).
pub(crate) fn read(generation: Generation, apxl: Option<&[u8]>) -> DocumentInfo {
    match (generation, apxl) {
        (Generation::Apxl2, Some(xml)) => from_apxl(xml),
        _ => DocumentInfo::default(),
    }
}

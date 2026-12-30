//! One self-contained HTML file: the viewer page with every picture and movie the slides
//! use inlined as a `data:` URI and the viewer script inlined.

use std::collections::BTreeMap;

use keynote::{mime_type, Presentation};

use crate::{ExportError, ExportOptions};

const BASE64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// `data:MIME;base64,...` for the bytes of `entry` (MIME from [`crate::browser_mime`]).
#[must_use]
pub fn data_uri(entry: &str, bytes: &[u8]) -> String {
    let mut out = format!("data:{};base64,", crate::browser_mime(entry, bytes));
    out.reserve(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = u32::from(b[0]) << 16 | u32::from(b[1]) << 8 | u32::from(b[2]);
        for (i, shift) in [18, 12, 6, 0].into_iter().enumerate() {
            if i <= chunk.len() {
                out.push(char::from(BASE64[(n >> shift & 63) as usize]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// What [`single_file_html`] made.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct SingleFile {
    /// The page.
    pub html: String,
    /// Bytes of all inlined entries, before base64 (which adds a third).
    pub inlined_bytes: u64,
    /// The part of `inlined_bytes` that is movies and sound.
    pub movie_bytes: u64,
}

/// The viewer page ([`crate::deck_html_for`]) for the slides `options` chooses, needing no
/// other file: entries the slides use are inlined in full (nothing is cut; check
/// [`SingleFile::inlined_bytes`] before sending a huge page), entries that cannot be read
/// are left out, and [`crate::VIEWER_JS`] is inlined.
///
/// # Errors
/// [`ExportError::Slides`] for a slide selection the deck does not have.
pub fn single_file_html(deck: &mut Presentation, options: &ExportOptions) -> Result<SingleFile, ExportError> {
    let indices = options.indices(deck)?;
    let title = options.title_for(deck).to_owned();
    Ok(single_file_for(deck, &title, &indices))
}

/// [`single_file_html`] for the slides at `indices`.
pub(crate) fn single_file_for(deck: &mut Presentation, title: &str, indices: &[usize]) -> SingleFile {
    let mut uris = BTreeMap::new();
    let (mut inlined_bytes, mut movie_bytes) = (0, 0);
    for entry in crate::used_entries_for(deck, indices) {
        let Ok(bytes) = deck.read_entry(&entry) else {
            continue;
        };
        let size = bytes.len() as u64;
        inlined_bytes += size;
        if matches!(mime_type(&entry).split('/').next(), Some("video" | "audio")) {
            movie_bytes += size;
        }
        let bytes = crate::browser_bytes(&entry, bytes);
        uris.insert(entry.clone(), data_uri(&entry, &bytes));
    }
    let url = |entry: &str| uris.get(entry).cloned().unwrap_or_default();
    let page = crate::deck_html_for(deck, title, indices, &url);
    let script = format!(
        "<script>{}</script>",
        crate::VIEWER_JS.replace("</script", "<\\/script")
    );
    let html = page.replace("<script src=\"viewer.js\" defer></script>", &script);
    SingleFile {
        html,
        inlined_bytes,
        movie_bytes,
    }
}

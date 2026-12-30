//! A deck's selected slides as a zip: `index.html`, `viewer.js` and `media/` files.

use std::io::{Cursor, Write};

use keynote::Presentation;
use keynote_render::{deck_html_for, safe_name, used_entries_for, VIEWER_JS};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

/// The zip for the slides at `indices` of `deck`, titled `title`.
pub(crate) fn export_zip(
    deck: &mut Presentation,
    title: &str,
    indices: &[usize],
) -> zip::result::ZipResult<Vec<u8>> {
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let text = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    let stored = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    let html = deck_html_for(deck, title, indices, &|entry| {
        format!("media/{}", safe_name(entry))
    });
    zip.start_file("index.html", text)?;
    zip.write_all(html.as_bytes())?;
    zip.start_file("viewer.js", text)?;
    zip.write_all(VIEWER_JS.as_bytes())?;
    for entry in used_entries_for(deck, indices) {
        if let Ok(bytes) = deck.read_entry(&entry) {
            zip.start_file(format!("media/{}", safe_name(&entry)), stored)?;
            zip.write_all(&keynote_render::browser_bytes(&entry, bytes))?;
        }
    }
    Ok(zip.finish()?.into_inner())
}

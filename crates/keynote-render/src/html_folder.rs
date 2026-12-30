//! The folder `kn html` writes: `index.html`, `viewer.js`, `media/`, and on request
//! `print.html` and `thumbnails/`.

use std::path::{Path, PathBuf};

use keynote::Presentation;

use crate::{ExportError, ExportOptions};

/// Where [`write_html_dir`] puts a package entry, relative to the folder:
/// `media/` and the entry's [`crate::safe_name`]. The pages link media this way.
#[must_use]
pub fn media_path(entry: &str) -> String {
    format!("media/{}", crate::safe_name(entry))
}

/// What [`write_html_dir`] wrote.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct HtmlFolder {
    /// The viewer page, `DIR/index.html`.
    pub index: PathBuf,
    /// How many slides the page holds.
    pub slides: usize,
    /// How many files were written into `DIR/media/` (files already there are kept).
    pub media_files: usize,
}

/// Writes the slides `options` chooses into `dir` (created when missing): the viewer page
/// ([`crate::deck_html_for`]), `viewer.js`, every picture and movie the slides use, and
/// with the options `print.html` ([`crate::print_html`]) and Keynote's thumbnails.
/// Entries that cannot be read are left out; the page shows them as missing.
///
/// # Errors
/// A bad slide selection, or a file that cannot be written.
pub fn write_html_dir(
    deck: &mut Presentation,
    dir: &Path,
    options: &ExportOptions,
) -> Result<HtmlFolder, ExportError> {
    let indices = options.indices(deck)?;
    let media_dir = dir.join("media");
    std::fs::create_dir_all(&media_dir)?;
    let mut media_files = 0;
    for entry in &crate::used_entries_for(deck, &indices) {
        let target = media_dir.join(crate::safe_name(entry));
        if target.exists() {
            continue;
        }
        if let Ok(bytes) = deck.read_entry(entry) {
            std::fs::write(target, crate::browser_bytes(entry, bytes))?;
            media_files += 1;
        }
    }
    let title = options.title_for(deck).to_owned();
    let url = |entry: &str| media_path(entry);
    let index = dir.join("index.html");
    std::fs::write(&index, crate::deck_html_for(deck, &title, &indices, &url))?;
    std::fs::write(dir.join("viewer.js"), crate::VIEWER_JS)?;
    if options.writes_print() {
        let page = crate::print_html(deck, &title, &indices, &url, None);
        std::fs::write(dir.join("print.html"), page)?;
    }
    if options.writes_thumbnails() {
        write_thumbnails(deck, &indices, &dir.join("thumbnails"))?;
    }
    Ok(HtmlFolder {
        index,
        slides: indices.len(),
        media_files,
    })
}

/// Keynote's thumbnail of each chosen slide as `DIR/N.EXT` (N counts from 1).
fn write_thumbnails(deck: &mut Presentation, indices: &[usize], dir: &Path) -> Result<(), ExportError> {
    std::fs::create_dir_all(dir)?;
    let thumbnails: Vec<(usize, String)> = indices
        .iter()
        .filter_map(|&i| Some((i, deck.slides().get(i)?.thumbnail.clone()?)))
        .collect();
    for (index, entry) in thumbnails {
        let extension = entry.rsplit('.').next().unwrap_or("jpg").to_ascii_lowercase();
        if let Ok(bytes) = deck.read_entry(&entry) {
            std::fs::write(dir.join(format!("{}.{extension}", index + 1)), bytes)?;
        }
    }
    Ok(())
}

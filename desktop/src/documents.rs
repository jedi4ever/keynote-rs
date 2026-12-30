//! Decks the user asked the app to open (double-click, Open With, File > Open, drag and drop,
//! the command line, macOS open events). The page never names a path: it gets an id and a
//! display name for each granted deck and may read each one once (ADR 0018, threat model).
//! A zipped `.key` is read as it is; a package folder is zipped in memory first, because the
//! player reads zip bytes only.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::Serialize;

use crate::package_zip::{self, PackageLimits};

/// The largest deck the viewer reads, as the player's cap and `Limits::default()` (512 MiB).
pub const MAX_DECK_BYTES: u64 = 512 * 1024 * 1024;
/// The longest display name the player accepts in a `keynote:open` message.
pub const MAX_NAME_CHARS: usize = 255;

/// A granted deck as the page sees it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OpenedDocument {
    /// What `read_opened` takes.
    pub id: u32,
    /// The file or folder name (no parent folders), as the player shows it.
    pub name: String,
}

#[derive(Default)]
struct Grants {
    next_id: u32,
    unlisted: Vec<u32>,
    paths: BTreeMap<u32, PathBuf>,
}

/// The granted decks, shared by the event handlers and the commands.
#[derive(Default)]
pub struct OpenedDocuments {
    grants: Mutex<Grants>,
}

impl OpenedDocuments {
    /// Grants the page one read of `path` if it is a regular file or a folder; returns
    /// whether it did.
    pub fn grant(&self, path: &Path) -> bool {
        let Ok(path) = path.canonicalize() else {
            return false;
        };
        if !path.is_file() && !path.is_dir() {
            return false;
        }
        let mut grants = self.lock();
        grants.next_id += 1;
        let id = grants.next_id;
        grants.unlisted.push(id);
        grants.paths.insert(id, path);
        true
    }

    /// The decks granted since the last call (each listed once).
    pub fn take(&self) -> Vec<OpenedDocument> {
        let mut grants = self.lock();
        let ids = std::mem::take(&mut grants.unlisted);
        ids.into_iter()
            .filter_map(|id| {
                let name = display_name(grants.paths.get(&id)?);
                Some(OpenedDocument { id, name })
            })
            .collect()
    }

    /// Whether any deck is granted and not yet read.
    pub fn has_unread(&self) -> bool {
        !self.lock().paths.is_empty()
    }

    /// The zip bytes of granted deck `id` and its display name; the grant is used up, read
    /// or not.
    ///
    /// # Errors
    /// An unknown or used id, a deck over [`MAX_DECK_BYTES`], or the I/O error.
    pub fn read(&self, id: u32) -> Result<(String, Vec<u8>), String> {
        let path = self
            .lock()
            .paths
            .remove(&id)
            .ok_or_else(|| format!("no open request {id}"))?;
        let name = display_name(&path);
        if path.is_dir() {
            let limits = PackageLimits {
                max_bytes: MAX_DECK_BYTES,
                ..PackageLimits::default()
            };
            let bytes = package_zip::zip_folder(&path, &limits).map_err(|e| format!("{name}: {e}"))?;
            return Ok((name, bytes));
        }
        let size = std::fs::metadata(&path)
            .map_err(|e| format!("{name}: {e}"))?
            .len();
        if size > MAX_DECK_BYTES {
            return Err(format!(
                "{name}: {size} bytes, more than the {MAX_DECK_BYTES} the viewer reads"
            ));
        }
        let bytes = std::fs::read(&path).map_err(|e| format!("{name}: {e}"))?;
        Ok((name, bytes))
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Grants> {
        // A panic while holding the lock cannot leave the maps inconsistent: keep going.
        self.grants
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

/// The name the player is given: the last path component, without control characters,
/// slashes or backslashes (the player refuses those), at most [`MAX_NAME_CHARS`].
#[must_use]
pub fn display_name(path: &Path) -> String {
    let raw = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let clean: String = raw
        .chars()
        .filter(|c| !c.is_control() && *c != '/' && *c != '\\')
        .take(MAX_NAME_CHARS)
        .collect();
    if clean.is_empty() {
        "deck.key".to_owned()
    } else {
        clean
    }
}

#[cfg(test)]
#[path = "documents_test.rs"]
mod tests;

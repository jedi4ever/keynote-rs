//! The decks under the served folder, addressed by their path relative to it, and a small
//! cache of opened decks (opening reads every object, so pages and media reuse them).

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use keynote::{Fill, Presentation};

const CACHE: usize = 6;
const MAX_DEPTH: usize = 16;

pub(crate) struct Decks {
    root: PathBuf,
    cache: Mutex<HashMap<String, Arc<Mutex<Presentation>>>>,
}

impl Decks {
    pub(crate) fn new(root: PathBuf) -> Self {
        Self {
            root,
            cache: Mutex::new(HashMap::new()),
        }
    }

    /// Every `.key` file or bundle below the root (not descending into bundles), as paths
    /// relative to it with `/` separators, sorted.
    pub(crate) fn list(&self) -> Vec<String> {
        let mut out = Vec::new();
        find(&self.root, &mut out, 0);
        let mut names: Vec<String> = out
            .iter()
            .filter_map(|p| p.strip_prefix(&self.root).ok())
            .map(|p| {
                p.components()
                    .map(|c| c.as_os_str().to_string_lossy())
                    .collect::<Vec<_>>()
                    .join("/")
            })
            .collect();
        names.sort();
        names
    }

    /// The opened deck at `relative`, which must be one of [`Self::list`] (so no path from
    /// a request reaches the file system unchecked).
    pub(crate) fn open(&self, relative: &str) -> Option<Arc<Mutex<Presentation>>> {
        if let Some(deck) = self.cache.lock().ok()?.get(relative) {
            return Some(Arc::clone(deck));
        }
        if !self.list().iter().any(|name| name == relative) {
            return None;
        }
        let path = relative
            .split('/')
            .fold(self.root.clone(), |p, part| p.join(part));
        let deck = Arc::new(Mutex::new(keynote::open(&path).ok()?));
        let mut cache = self.cache.lock().ok()?;
        if cache.len() >= CACHE {
            let evict = cache.keys().next()?.clone();
            cache.remove(&evict);
        }
        cache.insert(relative.to_owned(), Arc::clone(&deck));
        Some(deck)
    }
}

/// Package entries the rendered page may load: slide and master pictures, movies and
/// posters, and background pictures.
pub(crate) fn served_entries(deck: &Presentation) -> HashSet<String> {
    let mut entries = HashSet::new();
    let media = deck
        .slides()
        .iter()
        .flat_map(|s| s.media.iter())
        .chain(deck.masters().iter().flat_map(|m| m.media.iter()));
    for item in media {
        entries.extend(item.entry.iter().chain(item.poster.iter()).cloned());
    }
    for slide in deck.slides() {
        if let Some(Fill::Image {
            entry: Some(entry), ..
        }) = &slide.background
        {
            entries.insert(entry.clone());
        }
    }
    entries
}

fn find(dir: &Path, out: &mut Vec<PathBuf>, depth: usize) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if entry.file_name().to_string_lossy().starts_with('.') {
            continue;
        }
        if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("key")) {
            out.push(path);
        } else if depth < MAX_DEPTH && entry.file_type().is_ok_and(|t| t.is_dir()) {
            find(&path, out, depth + 1);
        }
    }
}

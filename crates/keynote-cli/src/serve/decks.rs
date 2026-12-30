//! The decks under the served folder, numbered in sorted path order, and a small cache of
//! opened decks (opening reads every object, so pages and media reuse them).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use keynote::Presentation;

const CACHE: usize = 6;
const MAX_DEPTH: usize = 16;

pub(crate) struct Decks {
    root: PathBuf,
    cache: Mutex<HashMap<usize, Arc<Mutex<Presentation>>>>,
}

impl Decks {
    pub(crate) fn new(root: PathBuf) -> Self {
        Self {
            root,
            cache: Mutex::new(HashMap::new()),
        }
    }

    /// Every `.key` file or bundle below the root (not descending into bundles), sorted.
    pub(crate) fn list(&self) -> Vec<PathBuf> {
        let mut out = Vec::new();
        find(&self.root, &mut out, 0);
        out.sort();
        out
    }

    pub(crate) fn relative(&self, path: &Path) -> String {
        path.strip_prefix(&self.root)
            .unwrap_or(path)
            .to_string_lossy()
            .into_owned()
    }

    /// The opened deck `number` (1-based), from the cache when possible.
    pub(crate) fn open(&self, number: usize) -> Option<Arc<Mutex<Presentation>>> {
        if let Some(deck) = self.cache.lock().ok()?.get(&number) {
            return Some(Arc::clone(deck));
        }
        let path = self.list().into_iter().nth(number.checked_sub(1)?)?;
        let deck = Arc::new(Mutex::new(keynote::open(&path).ok()?));
        let mut cache = self.cache.lock().ok()?;
        if cache.len() >= CACHE {
            let evict = *cache.keys().next()?;
            cache.remove(&evict);
        }
        cache.insert(number, Arc::clone(&deck));
        Some(deck)
    }
}

fn find(dir: &Path, out: &mut Vec<PathBuf>, depth: usize) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let is_key = path.extension().is_some_and(|e| e.eq_ignore_ascii_case("key"));
        let hidden = entry.file_name().to_string_lossy().starts_with('.');
        if hidden {
            continue;
        }
        if is_key {
            out.push(path);
        } else if depth < MAX_DEPTH && entry.file_type().is_ok_and(|t| t.is_dir()) {
            find(&path, out, depth + 1);
        }
    }
}

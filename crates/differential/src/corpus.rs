use std::path::{Path, PathBuf};

/// Every `.key` file or bundle in the numbered corpus folders, as (folder, path), sorted.
pub(crate) fn corpus_files(root: &Path) -> Vec<(String, PathBuf)> {
    let mut files = Vec::new();
    let Ok(folders) = std::fs::read_dir(root) else {
        return files;
    };
    for folder in folders.flatten() {
        let folder_name = folder.file_name().to_string_lossy().into_owned();
        let Ok(entries) = std::fs::read_dir(folder.path()) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().is_some_and(|e| e == "key") {
                files.push((folder_name.clone(), path));
            }
        }
    }
    files.sort();
    files
}

/// Slides libetonyek produced: `startSlide(` calls in the committed `.raw` trace. Older
/// traces prefix every call with `RawPainter::` (corpus: 5/media.key.raw).
pub(crate) fn oracle_slide_count(path: &Path) -> Option<usize> {
    let mut raw = path.as_os_str().to_owned();
    raw.push(".raw");
    let trace = std::fs::read_to_string(raw).ok()?;
    let calls = trace
        .lines()
        .map(str::trim_start)
        .map(|l| l.strip_prefix("RawPainter::").unwrap_or(l));
    Some(calls.filter(|l| l.starts_with("startSlide(")).count())
}

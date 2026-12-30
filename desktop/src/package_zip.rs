//! A Keynote package folder (Keynote 1 to 5 often saved decks as folders) as zip bytes, the
//! way Finder's *Compress* makes them: one top-level folder named like the package, every
//! regular file below it, stored without compression. The player only reads zip bytes; this
//! is what the browser asks people to do by hand. Symbolic links are skipped (never
//! followed), and the walk stops at a byte, file and depth cap before anything is read past
//! it.

use std::io::{Cursor, Write};
use std::path::{Path, PathBuf};

use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

/// Caps for one package.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PackageLimits {
    /// Total bytes of the files.
    pub max_bytes: u64,
    /// Number of files.
    pub max_files: usize,
    /// Folder nesting below the package.
    pub max_depth: usize,
}

impl Default for PackageLimits {
    fn default() -> Self {
        PackageLimits {
            max_bytes: 512 * 1024 * 1024,
            max_files: 100_000,
            max_depth: 32,
        }
    }
}

/// The regular files under `root` as (path, name in the zip), sorted, checked against
/// `limits` by their sizes before any is read.
///
/// # Errors
/// A cap is exceeded or a folder cannot be listed.
pub fn package_files(root: &Path, limits: &PackageLimits) -> Result<Vec<(PathBuf, String)>, String> {
    let top = root
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .ok_or("the package has no name")?;
    let mut found = Vec::new();
    let mut total: u64 = 0;
    let mut pending = vec![(root.to_path_buf(), top, 0usize)];
    while let Some((dir, prefix, depth)) = pending.pop() {
        if depth > limits.max_depth {
            return Err(format!("folders nested deeper than {}", limits.max_depth));
        }
        let mut entries: Vec<_> = std::fs::read_dir(&dir)
            .map_err(|e| e.to_string())?
            .filter_map(Result::ok)
            .collect();
        entries.sort_by_key(std::fs::DirEntry::file_name);
        for entry in entries {
            let name = format!("{prefix}/{}", entry.file_name().to_string_lossy());
            let Ok(meta) = std::fs::symlink_metadata(entry.path()) else {
                continue;
            };
            if meta.is_dir() {
                pending.push((entry.path(), name, depth + 1));
            } else if meta.is_file() {
                total = total.saturating_add(meta.len());
                if total > limits.max_bytes {
                    return Err(format!("more than {} bytes", limits.max_bytes));
                }
                if found.len() == limits.max_files {
                    return Err(format!("more than {} files", limits.max_files));
                }
                found.push((entry.path(), name));
            }
        }
    }
    found.sort_by(|a, b| a.1.cmp(&b.1));
    Ok(found)
}

/// The package folder `root` as stored zip bytes.
///
/// # Errors
/// See [`package_files`]; a file cannot be read or grew past the cap meanwhile.
pub fn zip_folder(root: &Path, limits: &PackageLimits) -> Result<Vec<u8>, String> {
    let files = package_files(root, limits)?;
    let options = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Stored)
        .large_file(false);
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    let mut total: u64 = 0;
    for (path, name) in files {
        let bytes = std::fs::read(&path).map_err(|e| format!("{name}: {e}"))?;
        total = total.saturating_add(bytes.len() as u64);
        if total > limits.max_bytes {
            return Err(format!("more than {} bytes", limits.max_bytes));
        }
        writer.start_file(name, options).map_err(|e| e.to_string())?;
        writer.write_all(&bytes).map_err(|e| e.to_string())?;
    }
    let cursor = writer.finish().map_err(|e| e.to_string())?;
    Ok(cursor.into_inner())
}

#[cfg(test)]
#[path = "package_zip_test.rs"]
mod tests;

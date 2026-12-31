use std::io::{Read, Seek};

use crate::{IworkError, Limits};

/// A readable, seekable source; `Send` so opened presentations can move between threads.
pub(crate) trait ReadSeek: Read + Seek + Send {}
impl<T: Read + Seek + Send> ReadSeek for T {}

pub(crate) type ZipSource = zip::ZipArchive<Box<dyn ReadSeek>>;

/// Opens a zip and lists its files as `(name, index)`, skipping folders and macOS
/// `__MACOSX/` resource-fork copies.
pub(crate) fn index_zip(
    reader: Box<dyn ReadSeek>,
    limits: &Limits,
) -> Result<(ZipSource, Vec<(String, usize)>), IworkError> {
    let mut archive = zip::ZipArchive::new(reader).map_err(|e| IworkError::NotAPackage(e.to_string()))?;
    IworkError::check(
        "entries in the zip",
        archive.len() as u64,
        limits.max_entries as u64,
    )?;
    let mut names = Vec::new();
    for index in 0..archive.len() {
        let entry = archive
            .by_index_raw(index)
            .map_err(|e| IworkError::Zip(e.to_string()))?;
        let name = entry
            .name()
            .map_err(|e| IworkError::Zip(e.to_string()))?
            .trim_start_matches("./")
            .to_owned();
        if entry.is_dir() || name.starts_with("__MACOSX/") || name.is_empty() {
            continue;
        }
        names.push((name, index));
    }
    Ok((archive, names))
}

/// Reads entry `index`, refusing sizes above `limits.max_entry_bytes`.
pub(crate) fn read_entry(
    archive: &mut ZipSource,
    index: usize,
    limits: &Limits,
) -> Result<Vec<u8>, IworkError> {
    let entry = archive
        .by_index(index)
        .map_err(|e| IworkError::Zip(e.to_string()))?;
    IworkError::check("entry size", entry.size(), limits.max_entry_bytes)?;
    let mut bytes = Vec::new();
    entry
        .take(limits.max_entry_bytes.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|e| IworkError::Zip(e.to_string()))?;
    IworkError::check("entry size", bytes.len() as u64, limits.max_entry_bytes)?;
    Ok(bytes)
}

/// Entry `index` as stored (not decompressed) with its compression method number, for
/// methods the zip reader does not know (the iWork '09 lock's own).
pub(crate) fn read_raw_entry(
    archive: &mut ZipSource,
    index: usize,
    limits: &Limits,
) -> Result<(u16, Vec<u8>), IworkError> {
    let entry = archive
        .by_index_raw(index)
        .map_err(|e| IworkError::Zip(e.to_string()))?;
    // The zip crate names only the methods it decodes; the number is the stored one.
    #[allow(deprecated)]
    let method = entry.compression().to_u16();
    IworkError::check("entry size", entry.compressed_size(), limits.max_entry_bytes)?;
    let mut bytes = Vec::new();
    entry
        .take(limits.max_entry_bytes.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|e| IworkError::Zip(e.to_string()))?;
    IworkError::check("entry size", bytes.len() as u64, limits.max_entry_bytes)?;
    Ok((method, bytes))
}

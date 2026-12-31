//! The document container: a zip file, a zip with a nested `Index.zip`, or a bundle folder
//! (with or without `Index.zip`). Entry names are normalised to `/`-separated paths
//! relative to the document root; facts in `docs/format/package.md`. A password-protected
//! package opens locked; [`Package::unlock`] decrypts its entries on read (ADR 0044).

mod lock;
mod lock09;
mod locked_read;
mod root_prefix;
mod zip_entries;

use std::collections::BTreeMap;
use std::fs::File;
use std::io::Cursor;
use std::path::{Path, PathBuf};

use crate::{IworkError, Limits};
pub use lock::{Protection, ProtectionScheme};
use locked_read::LockState;
use zip_entries::{index_zip, read_entry, ZipSource};

/// How the document is stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContainerShape {
    /// One zip file holding the document's files.
    Zip,
    /// A zip file whose `Index/` lives in a nested `Index.zip` (Keynote 6 era).
    ZipWithIndexZip,
    /// A folder (macOS package) holding the document's files.
    Bundle,
    /// A folder whose `Index/` lives in a nested `Index.zip`.
    BundleWithIndexZip,
}

enum Location {
    Outer(usize),
    Inner(usize),
    File(PathBuf),
}

/// An opened document container; entries are read on request.
pub struct Package {
    shape: ContainerShape,
    outer: Option<ZipSource>,
    inner: Option<ZipSource>,
    entries: BTreeMap<String, Location>,
    limits: Limits,
    lock: Option<LockState>,
}

impl Package {
    /// Opens a zip file or a bundle folder.
    ///
    /// # Errors
    /// [`IworkError::Io`] when unreadable, [`IworkError::NotAPackage`] for other files.
    pub fn open(path: &Path, limits: &Limits) -> Result<Self, IworkError> {
        if path.is_dir() {
            return Self::open_bundle(path, limits);
        }
        let file = File::open(path).map_err(|e| IworkError::Io(format!("{}: {e}", path.display())))?;
        Self::from_zip(Box::new(file), limits)
    }

    /// Opens a zip file held in memory.
    ///
    /// # Errors
    /// [`IworkError::NotAPackage`] when `bytes` is not a zip file.
    pub fn from_bytes(bytes: Vec<u8>, limits: &Limits) -> Result<Self, IworkError> {
        Self::from_zip(Box::new(Cursor::new(bytes)), limits)
    }

    fn from_zip(mut reader: Box<dyn zip_entries::ReadSeek>, limits: &Limits) -> Result<Self, IworkError> {
        let lock09 = lock09::find(&mut *reader);
        let (outer, names) = index_zip(reader, limits)?;
        let names = root_prefix::strip(names);
        let entries = names
            .into_iter()
            .map(|(name, index)| (name, Location::Outer(index)))
            .collect();
        let mut package = Self {
            shape: ContainerShape::Zip,
            outer: Some(outer),
            inner: None,
            entries,
            limits: limits.clone(),
            lock: lock09.map(|(verifier, hint)| LockState::iwork09(verifier, hint)),
        };
        package.find_lock()?;
        if package.lock.is_none() && package.entries.contains_key("Index.zip") {
            let bytes = package.read_stored("Index.zip")?;
            package.attach_index_zip(bytes)?;
            package.shape = ContainerShape::ZipWithIndexZip;
        }
        Ok(package)
    }

    fn open_bundle(root: &Path, limits: &Limits) -> Result<Self, IworkError> {
        let mut entries = BTreeMap::new();
        let mut pending = vec![root.to_path_buf()];
        while let Some(dir) = pending.pop() {
            let listing =
                std::fs::read_dir(&dir).map_err(|e| IworkError::Io(format!("{}: {e}", dir.display())))?;
            for item in listing {
                let path = item.map_err(|e| IworkError::Io(e.to_string()))?.path();
                if path.is_dir() {
                    pending.push(path);
                } else if let Ok(relative) = path.strip_prefix(root) {
                    let name = relative
                        .components()
                        .map(|c| c.as_os_str().to_string_lossy())
                        .collect::<Vec<_>>();
                    entries.insert(name.join("/"), Location::File(path.clone()));
                    IworkError::check(
                        "entries in the bundle",
                        entries.len() as u64,
                        limits.max_entries as u64,
                    )?;
                }
            }
        }
        let mut package = Self {
            shape: ContainerShape::Bundle,
            outer: None,
            inner: None,
            entries,
            limits: limits.clone(),
            lock: None,
        };
        package.find_lock()?;
        if package.lock.is_none() && package.entries.contains_key("Index.zip") {
            let bytes = package.read_stored("Index.zip")?;
            package.attach_index_zip(bytes)?;
            package.shape = ContainerShape::BundleWithIndexZip;
        }
        Ok(package)
    }

    fn attach_index_zip(&mut self, bytes: Vec<u8>) -> Result<(), IworkError> {
        let (inner, names) = index_zip(Box::new(Cursor::new(bytes)), &self.limits)?;
        self.entries.remove("Index.zip");
        for (name, index) in names {
            self.entries.insert(name, Location::Inner(index));
        }
        self.inner = Some(inner);
        Ok(())
    }

    /// How the document is stored.
    #[must_use]
    pub fn shape(&self) -> ContainerShape {
        self.shape
    }

    /// Entry names, sorted.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.entries.keys().map(String::as_str)
    }

    /// Whether an entry exists.
    #[must_use]
    pub fn contains(&self, name: &str) -> bool {
        self.entries.contains_key(name)
    }

    /// Reads one entry (decrypted, when the package is password protected and unlocked).
    ///
    /// # Errors
    /// [`IworkError::EntryMissing`], [`IworkError::LimitExceeded`] above
    /// `max_entry_bytes`, [`IworkError::Locked`] for an encrypted entry of a package not yet
    /// unlocked, or I/O, zip and decryption errors.
    pub fn read(&mut self, name: &str) -> Result<Vec<u8>, IworkError> {
        self.read_through_lock(name)
    }

    /// Entry `name` as stored in the container.
    fn read_stored(&mut self, name: &str) -> Result<Vec<u8>, IworkError> {
        let missing = || IworkError::EntryMissing(name.to_owned());
        match self.entries.get(name).ok_or_else(missing)? {
            Location::Outer(index) => {
                read_entry(self.outer.as_mut().ok_or_else(missing)?, *index, &self.limits)
            }
            Location::Inner(index) => {
                read_entry(self.inner.as_mut().ok_or_else(missing)?, *index, &self.limits)
            }
            Location::File(path) => {
                let size = std::fs::metadata(path)
                    .map_err(|e| IworkError::Io(e.to_string()))?
                    .len();
                IworkError::check("entry size", size, self.limits.max_entry_bytes)?;
                std::fs::read(path).map_err(|e| IworkError::Io(format!("{}: {e}", path.display())))
            }
        }
    }
}

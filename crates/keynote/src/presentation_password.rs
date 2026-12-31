//! Opening password-protected presentations (ADR 0044): the package is unlocked with the
//! password before anything is read. A deck without a lock opens as usual.

use std::path::Path;

use iwork_core::package::{Package, Protection};
use iwork_core::Limits;

use crate::{KeynoteError, Presentation};

/// Opens a `.key` file or bundle folder that may be password protected.
///
/// # Errors
/// [`KeynoteError::WrongPassword`], or see [`KeynoteError`].
pub fn open_with_password(path: impl AsRef<Path>, password: &str) -> Result<Presentation, KeynoteError> {
    let path = path.as_ref();
    let limits = Limits::default();
    let mut package = Package::open(path, &limits)?;
    package.unlock(password)?;
    Ok(Presentation::load(package, &limits)?.named_after(path))
}

/// Opens a zipped presentation held in memory that may be password protected.
///
/// # Errors
/// [`KeynoteError::WrongPassword`], or see [`KeynoteError`].
pub fn open_bytes_with_password(bytes: Vec<u8>, password: &str) -> Result<Presentation, KeynoteError> {
    let limits = Limits::default();
    let mut package = Package::from_bytes(bytes, &limits)?;
    package.unlock(password)?;
    Presentation::load(package, &limits)
}

impl Presentation {
    /// The password protection the file has (it was opened with its password), if any.
    #[must_use]
    pub fn protection(&self) -> Option<&Protection> {
        self.package_ref().protection()
    }
}

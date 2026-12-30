use std::fmt;

use iwork_core::IworkError;

/// Why a presentation could not be opened.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum KeynoteError {
    /// The container or an object archive could not be read.
    Package(IworkError),
    /// The package is not a Keynote presentation; the text says what was found.
    NotKeynote(String),
    /// The package is encrypted (`.iwph` entry); a password would be needed.
    PasswordProtected,
    /// The gzip-compressed XML does not decompress.
    BadGzip(String),
    /// The APXL XML is not well-formed.
    BadXml(String),
}

impl fmt::Display for KeynoteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Package(error) => error.fmt(f),
            Self::NotKeynote(found) => write!(f, "not a Keynote presentation ({found})"),
            Self::PasswordProtected => f.write_str("the presentation is password protected"),
            Self::BadGzip(message) => write!(f, "damaged gzip XML: {message}"),
            Self::BadXml(message) => write!(f, "damaged XML: {message}"),
        }
    }
}

impl std::error::Error for KeynoteError {}

impl From<IworkError> for KeynoteError {
    fn from(error: IworkError) -> Self {
        Self::Package(error)
    }
}

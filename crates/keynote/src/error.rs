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
    /// The package is password protected (`.iwpv2`, `.iwph`, or the iWork '09 lock in the zip
    /// directory) and was opened without its password; `hint` is the author's hint, if stored.
    PasswordProtected {
        /// The password hint stored in the file.
        hint: Option<String>,
    },
    /// The password given does not open the presentation.
    WrongPassword,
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
            Self::PasswordProtected { hint: None } => f.write_str("the presentation is password protected"),
            Self::PasswordProtected { hint: Some(hint) } => {
                write!(f, "the presentation is password protected (hint: {hint})")
            }
            Self::WrongPassword => f.write_str("the password does not open this presentation"),
            Self::BadGzip(message) => write!(f, "damaged gzip XML: {message}"),
            Self::BadXml(message) => write!(f, "damaged XML: {message}"),
        }
    }
}

impl std::error::Error for KeynoteError {}

impl From<IworkError> for KeynoteError {
    fn from(error: IworkError) -> Self {
        match error {
            IworkError::WrongPassword => Self::WrongPassword,
            other => Self::Package(other),
        }
    }
}

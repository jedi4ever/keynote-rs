use std::fmt;

/// Why a package or component could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum IworkError {
    /// The file or folder could not be read.
    Io(String),
    /// The input is neither a zip file nor a bundle folder.
    NotAPackage(String),
    /// The zip structure is damaged.
    Zip(String),
    /// The package has no entry with this name.
    EntryMissing(String),
    /// A size or count is above the configured [`crate::Limits`].
    LimitExceeded {
        /// What was measured.
        what: &'static str,
        /// The limit.
        limit: u64,
        /// The size or count found.
        actual: u64,
    },
    /// A component uses a codec other than Snappy chunks (e.g. LZFSE `bvx` blocks).
    UnsupportedCodec {
        /// Component name.
        component: String,
        /// Its first bytes.
        magic: [u8; 4],
    },
    /// A Snappy chunk is truncated or does not decode.
    BadChunk {
        /// Component name.
        component: String,
        /// Offset of the chunk header in the component file.
        offset: usize,
    },
    /// An archive (object) in the decompressed stream does not validate.
    BadArchive {
        /// Component name.
        component: String,
        /// Offset of the archive in the decompressed stream.
        offset: usize,
    },
}

impl fmt::Display for IworkError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(message) => write!(f, "cannot read: {message}"),
            Self::NotAPackage(message) => write!(f, "not an iWork package: {message}"),
            Self::Zip(message) => write!(f, "damaged zip: {message}"),
            Self::EntryMissing(name) => write!(f, "no entry named {name}"),
            Self::LimitExceeded { what, limit, actual } => {
                write!(f, "{what} is {actual}, above the limit of {limit}")
            }
            Self::UnsupportedCodec { component, magic } => {
                write!(f, "{component}: unsupported codec (starts with {magic:02x?})")
            }
            Self::BadChunk { component, offset } => write!(f, "{component}: bad chunk at {offset}"),
            Self::BadArchive { component, offset } => {
                write!(f, "{component}: bad object archive at stream offset {offset}")
            }
        }
    }
}

impl std::error::Error for IworkError {}

impl IworkError {
    /// `Err(LimitExceeded)` when `actual` is above `limit`.
    ///
    /// # Errors
    /// [`IworkError::LimitExceeded`].
    pub fn check(what: &'static str, actual: u64, limit: u64) -> Result<(), Self> {
        if actual > limit {
            Err(Self::LimitExceeded { what, limit, actual })
        } else {
            Ok(())
        }
    }
}

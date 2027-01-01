//! Errors a caller can get from building or writing a presentation.

use crate::Emu;

/// Why a presentation could not be written, or a table change was refused.
#[derive(Debug)]
#[non_exhaustive]
pub enum Error {
    /// The slide size is outside what PowerPoint opens: each side from 914,400 EMU
    /// (1 inch) to 51,206,400 EMU (56 inches).
    SlideSize {
        /// The width asked for.
        width: Emu,
        /// The height asked for.
        height: Emu,
    },
    /// The bytes are not a PNG, JPEG, GIF, BMP or TIFF picture.
    UnknownImageFormat,
    /// The file extension is not one of the movie or sound formats PowerPoint embeds.
    UnknownMediaFormat(String),
    /// A merge of table cells that leaves the table, is empty or overlaps another.
    Merge {
        /// The merge's top row.
        row: usize,
        /// The merge's left column.
        column: usize,
        /// Rows asked for.
        rows: usize,
        /// Columns asked for.
        columns: usize,
        /// What is wrong with it.
        reason: &'static str,
    },
    /// Writing the package failed.
    Io(std::io::Error),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::SlideSize { width, height } => write!(
                f,
                "slide size {width} x {height} EMU is outside what PowerPoint opens \
                 (914400 to 51206400 EMU a side)"
            ),
            Error::UnknownImageFormat => f.write_str("not a PNG, JPEG, GIF, BMP or TIFF picture"),
            Error::UnknownMediaFormat(ext) => {
                write!(f, "`{ext}` is not a movie or sound format PowerPoint embeds")
            }
            Error::Merge {
                row,
                column,
                rows,
                columns,
                reason,
            } => {
                write!(
                    f,
                    "cannot merge {rows} x {columns} cells at row {row}, column {column}: {reason}"
                )
            }
            Error::Io(e) => write!(f, "cannot write the package: {e}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Io(e) => Some(e),
            _ => None,
        }
    }
}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Error {
        Error::Io(e)
    }
}

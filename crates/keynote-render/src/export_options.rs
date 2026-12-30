//! Options for the high-level conversions ([`crate::PresentationExt`]) and their error.

use std::fmt;
use std::ops::{Bound, RangeBounds};

use keynote::Presentation;

/// What to convert and how: the slides, the page title, and for
/// [`crate::PresentationExt::write_html_dir_with`] the extra files. Build it with
/// `ExportOptions::default()` and the methods below.
///
/// ```
/// use keynote_render::prelude::*;
/// let options = ExportOptions::default().slides(1..=3).title("Talk").print(true);
/// # let _ = options;
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct ExportOptions {
    slides: Option<String>,
    title: Option<String>,
    print: bool,
    thumbnails: bool,
}

impl ExportOptions {
    /// Only the slides in `range`, numbered from 1 as Keynote shows them: `2..=4`, `3..`,
    /// `..=5`. A slide past the end is an [`ExportError::Slides`] when converting.
    #[must_use]
    pub fn slides(mut self, range: impl RangeBounds<usize>) -> Self {
        let first = match range.start_bound() {
            Bound::Included(n) => n.to_string(),
            Bound::Excluded(n) => n.saturating_add(1).to_string(),
            Bound::Unbounded => String::new(),
        };
        let last = match range.end_bound() {
            Bound::Included(n) => n.to_string(),
            Bound::Excluded(n) => n.saturating_sub(1).to_string(),
            Bound::Unbounded => String::new(),
        };
        self.slides = Some(format!("{first}-{last}"));
        self
    }

    /// Only the slides in a list as `kn html --slides` takes it: `1-3, 7, 10-` or `all`.
    #[must_use]
    pub fn slide_list(mut self, list: &str) -> Self {
        self.slides = Some(list.to_owned());
        self
    }

    /// The page title (default: [`Presentation::name`], else `Presentation`).
    #[must_use]
    pub fn title(mut self, title: &str) -> Self {
        self.title = Some(title.to_owned());
        self
    }

    /// Also write `print.html` (one slide per page, for printing to PDF) into the folder.
    #[must_use]
    pub fn print(mut self, on: bool) -> Self {
        self.print = on;
        self
    }

    /// Also write Keynote's own thumbnail of each slide as `thumbnails/N.jpg` (N from 1).
    #[must_use]
    pub fn thumbnails(mut self, on: bool) -> Self {
        self.thumbnails = on;
        self
    }

    /// Whether `print.html` is written.
    #[must_use]
    pub fn writes_print(&self) -> bool {
        self.print
    }

    /// Whether the thumbnails are written.
    #[must_use]
    pub fn writes_thumbnails(&self) -> bool {
        self.thumbnails
    }

    /// The title for `deck`.
    #[must_use]
    pub fn title_for<'a>(&'a self, deck: &'a Presentation) -> &'a str {
        self.title.as_deref().or(deck.name()).unwrap_or("Presentation")
    }

    /// The chosen slides of `deck` as indices from 0, sorted.
    ///
    /// # Errors
    /// [`ExportError::Slides`] when the list names a slide the deck does not have.
    pub fn indices(&self, deck: &Presentation) -> Result<Vec<usize>, ExportError> {
        let list = self.slides.as_deref().unwrap_or("all");
        crate::parse_slides(list, deck.slide_count()).map_err(ExportError::Slides)
    }
}

/// Why a conversion failed.
#[derive(Debug)]
#[non_exhaustive]
pub enum ExportError {
    /// The slide selection names slides the deck does not have, or does not parse.
    Slides(String),
    /// A file or folder could not be written.
    Io(std::io::Error),
}

impl fmt::Display for ExportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Slides(message) => f.write_str(message),
            Self::Io(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for ExportError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::Slides(_) => None,
        }
    }
}

impl From<std::io::Error> for ExportError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

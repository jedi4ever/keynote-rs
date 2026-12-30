//! The high-level layer (ADR 0016): one method per output on [`Presentation`].

use std::path::Path;

use keynote::Presentation;

use crate::{media_path, ExportError, ExportOptions, HtmlFolder, SingleFile};

mod sealed {
    pub trait Sealed {}
    impl Sealed for keynote::Presentation {}
}

/// Conversions of a [`Presentation`]: bring them in with `use keynote_render::prelude::*`.
///
/// Every method wraps a low-level function of this crate (named in its docs) with the
/// defaults `kn` uses: all slides, the title from [`ExportOptions::title_for`], pictures
/// and movies linked as [`media_path`] (`media/NAME`, where [`Self::write_html_dir`] puts
/// them). The `_with` forms take [`ExportOptions`].
///
/// ```
/// use keynote_render::prelude::*;
/// # let xml = br#"<key:presentation xmlns:key="k"><key:slide-list><key:slide/></key:slide-list></key:presentation>"#;
/// # let bytes = iwork_testkit::zip_package(&[("index.apxl", xml)], false);
/// let deck = open_bytes(bytes)?;
/// assert!(deck.to_markdown().starts_with("# Presentation"));
/// let html = deck.to_html_with(&ExportOptions::default().slides(1..=1))?;
/// assert!(html.contains("id=\"s1\""));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub trait PresentationExt: sealed::Sealed {
    /// The deck as Markdown ([`crate::deck_markdown`]): per slide its text, tables,
    /// pictures, movies and notes.
    fn to_markdown(&self) -> String;

    /// The viewer page with every slide ([`crate::deck_html`]). It loads `viewer.js`
    /// ([`crate::VIEWER_JS`]) and the media from `media/`; [`Self::write_html_dir`] writes
    /// all of them.
    fn to_html(&self) -> String;

    /// [`Self::to_html`] for the slides and title in `options`.
    ///
    /// # Errors
    /// [`ExportError::Slides`] for a slide selection the deck does not have.
    fn to_html_with(&self, options: &ExportOptions) -> Result<String, ExportError>;

    /// A page with one slide per printed page, for "Save as PDF" ([`crate::print_html`]).
    fn to_print_html(&self) -> String;

    /// [`Self::to_print_html`] for the slides and title in `options`.
    ///
    /// # Errors
    /// [`ExportError::Slides`] for a slide selection the deck does not have.
    fn to_print_html_with(&self, options: &ExportOptions) -> Result<String, ExportError>;

    /// One self-contained page with every slide, pictures, movies and the viewer script
    /// inlined ([`crate::single_file_html`], `kn html --single-file`).
    fn to_single_file_html(&mut self) -> SingleFile;

    /// [`Self::to_single_file_html`] for the slides and title in `options`.
    ///
    /// # Errors
    /// [`ExportError::Slides`] for a slide selection the deck does not have.
    fn to_single_file_html_with(&mut self, options: &ExportOptions) -> Result<SingleFile, ExportError>;

    /// Writes the folder `kn html` writes ([`crate::write_html_dir`]): `index.html`,
    /// `viewer.js` and `media/`.
    ///
    /// # Errors
    /// A file or folder that cannot be written.
    fn write_html_dir(&mut self, dir: impl AsRef<Path>) -> Result<HtmlFolder, ExportError>;

    /// [`Self::write_html_dir`] with `options` (slides, title, `print.html`, thumbnails).
    ///
    /// # Errors
    /// A bad slide selection, or a file or folder that cannot be written.
    fn write_html_dir_with(
        &mut self,
        dir: impl AsRef<Path>,
        options: &ExportOptions,
    ) -> Result<HtmlFolder, ExportError>;
}

fn all() -> ExportOptions {
    ExportOptions::default()
}

impl PresentationExt for Presentation {
    fn to_markdown(&self) -> String {
        crate::deck_markdown(self, all().title_for(self), &|e| media_path(e))
    }

    fn to_html(&self) -> String {
        crate::deck_html(self, all().title_for(self), &|e| media_path(e))
    }

    fn to_html_with(&self, options: &ExportOptions) -> Result<String, ExportError> {
        let indices = options.indices(self)?;
        let title = options.title_for(self);
        Ok(crate::deck_html_for(self, title, &indices, &|e| media_path(e)))
    }

    fn to_print_html(&self) -> String {
        let slides: Vec<usize> = (0..self.slide_count()).collect();
        crate::print_html(self, all().title_for(self), &slides, &|e| media_path(e), None)
    }

    fn to_print_html_with(&self, options: &ExportOptions) -> Result<String, ExportError> {
        let indices = options.indices(self)?;
        let title = options.title_for(self);
        Ok(crate::print_html(self, title, &indices, &|e| media_path(e), None))
    }

    fn to_single_file_html(&mut self) -> SingleFile {
        let slides: Vec<usize> = (0..self.slide_count()).collect();
        let title = all().title_for(self).to_owned();
        crate::single_file::single_file_for(self, &title, &slides)
    }

    fn to_single_file_html_with(&mut self, options: &ExportOptions) -> Result<SingleFile, ExportError> {
        crate::single_file_html(self, options)
    }

    fn write_html_dir(&mut self, dir: impl AsRef<Path>) -> Result<HtmlFolder, ExportError> {
        crate::write_html_dir(self, dir.as_ref(), &all())
    }

    fn write_html_dir_with(
        &mut self,
        dir: impl AsRef<Path>,
        options: &ExportOptions,
    ) -> Result<HtmlFolder, ExportError> {
        crate::write_html_dir(self, dir.as_ref(), options)
    }
}

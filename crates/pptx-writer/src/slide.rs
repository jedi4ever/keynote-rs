//! Slides and the presentation.

use crate::{Emu, Error, Fill, Movie, Picture, Shape, Table};

/// An object on a slide.
#[derive(Debug, Clone, PartialEq)]
pub enum Item {
    /// A shape or text box.
    Shape(Shape),
    /// A picture.
    Picture(Picture),
    /// A table.
    Table(Table),
    /// A movie or sound.
    Movie(Movie),
}

impl From<Shape> for Item {
    fn from(shape: Shape) -> Item {
        Item::Shape(shape)
    }
}

impl From<Picture> for Item {
    fn from(picture: Picture) -> Item {
        Item::Picture(picture)
    }
}

impl From<Table> for Item {
    fn from(table: Table) -> Item {
        Item::Table(table)
    }
}

impl From<Movie> for Item {
    fn from(movie: Movie) -> Item {
        Item::Movie(movie)
    }
}

/// One slide: its background, its objects back to front, its speaker notes.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Slide {
    /// The slide's own background; `None` shows the master's (white).
    pub background: Option<Fill>,
    /// Objects, back to front.
    pub items: Vec<Item>,
    /// Speaker notes; `\n` separates paragraphs.
    pub notes: Option<String>,
    /// Left out of the slide show (still in the file).
    pub hidden: bool,
}

impl Slide {
    /// An empty slide.
    #[must_use]
    pub fn new() -> Slide {
        Slide::default()
    }

    /// Adds an object in front of the others.
    pub fn push(&mut self, item: impl Into<Item>) {
        self.items.push(item.into());
    }

    /// With this background.
    #[must_use]
    pub fn background(self, fill: Fill) -> Slide {
        Slide {
            background: Some(fill),
            ..self
        }
    }

    /// With speaker notes.
    #[must_use]
    pub fn notes(self, notes: impl Into<String>) -> Slide {
        Slide {
            notes: Some(notes.into()),
            ..self
        }
    }

    /// Hidden in the slide show, or not.
    #[must_use]
    pub fn hidden(self, hidden: bool) -> Slide {
        Slide { hidden, ..self }
    }
}

/// A presentation: the slide size and the slides.
#[derive(Debug, Clone, PartialEq)]
pub struct Presentation {
    /// Slide width (914,400 to 51,206,400 EMU).
    pub width: Emu,
    /// Slide height (914,400 to 51,206,400 EMU).
    pub height: Emu,
    /// The slides in order.
    pub slides: Vec<Slide>,
    /// The document title (file properties).
    pub title: Option<String>,
}

impl Presentation {
    /// No slides yet, slides `width` x `height`.
    #[must_use]
    pub fn new(width: Emu, height: Emu) -> Presentation {
        Presentation {
            width,
            height,
            slides: Vec::new(),
            title: None,
        }
    }

    /// Adds a slide at the end.
    pub fn push(&mut self, slide: Slide) {
        self.slides.push(slide);
    }

    /// Writes the .pptx package to `out`.
    ///
    /// # Errors
    /// [`Error::SlideSize`] for a slide size PowerPoint cannot open, [`Error::Io`] when
    /// writing fails.
    pub fn write<W: std::io::Write + std::io::Seek>(&self, out: W) -> Result<(), Error> {
        crate::write::package(self, out)
    }

    /// The .pptx package as bytes.
    ///
    /// # Errors
    /// As [`Presentation::write`].
    pub fn to_bytes(&self) -> Result<Vec<u8>, Error> {
        let mut out = std::io::Cursor::new(Vec::new());
        self.write(&mut out)?;
        Ok(out.into_inner())
    }
}

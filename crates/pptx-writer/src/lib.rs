//! Writes PowerPoint presentations (`.pptx`, ECMA-376 PresentationML) from a small model:
//! slides holding text boxes, shapes drawn from paths, pictures, tables, movies and sounds,
//! with backgrounds, speaker notes and links.
//!
//! Every object is placed directly on its slide: the package has one blank master and
//! layout and a minimal theme, and no placeholders. Nothing is read back; there are no
//! masters, layouts or themes of your own, no charts and no animations (see the README).
//!
//! ```
//! use pptx_writer::{Color, Emu, Fill, Paragraph, Presentation, Run, Shape, Slide, TextBody, Transform};
//!
//! let pt = Emu::from_points;
//! let mut deck = Presentation::new(pt(960.0), pt(540.0));
//! let mut slide = Slide::new().background(Fill::solid(Color::rgb(0x1E, 0x88, 0xE5)));
//! let title = TextBody::new().paragraph(Paragraph::new().run(Run::new("Hello").size(48.0).bold(true)));
//! slide.push(Shape::text_box(Transform::new(pt(60.0), pt(40.0), pt(840.0), pt(100.0)), title));
//! deck.push(slide.notes("Say hello."));
//! let bytes = deck.to_bytes()?;
//! assert!(bytes.starts_with(b"PK"));
//! # Ok::<(), pptx_writer::Error>(())
//! ```
//!
//! Lengths are [`Emu`] (12,700 per point); angles are degrees clockwise; opacities and
//! fractions are 0.0 to 1.0. Values outside what the file format can hold are kept to its
//! limits, so no input makes the writer panic; a slide size PowerPoint cannot open is an
//! [`Error`].

mod bullet;
mod color;
mod error;
mod fill;
mod geometry;
mod line;
mod media;
mod paragraph;
mod picture;
mod run;
mod shape;
mod slide;
mod tab_stop;
mod table;
mod text;
mod units;
mod write;

pub use bullet::Bullet;
pub use color::{Color, GradientStop};
pub use error::Error;
pub use fill::{Fill, PictureFill};
pub use geometry::{Geometry, Path, PathOp, Reflection, Shadow};
pub use line::{Dash, Line, LineCap, LineEnd, LineEndKind, LineEndSize};
pub use media::{Image, ImageFormat, MediaFile};
pub use paragraph::{Align, Paragraph, Spacing};
pub use picture::{Movie, Picture};
pub use run::{Caps, Run, Strike, Underline};
pub use shape::Shape;
pub use slide::{Item, Presentation, Slide};
pub use tab_stop::{TabAlign, TabStop};
pub use table::{Borders, Cell, Table};
pub use text::{Anchor, Autofit, Insets, TextBody};
pub use units::{Emu, Transform};

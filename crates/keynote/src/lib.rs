//! Clean-room reader for Apple Keynote presentations of every generation:
//! Keynote 1 (`presentation.apxl`), Keynote 2 to 5 (`index.apxl`) and Keynote 6 onwards
//! (`Index/*.iwa` protobuf objects).
//!
//! ```no_run
//! let deck = keynote::open(std::path::Path::new("talk.key"))?;
//! println!("{:?} stored as {:?}", deck.generation(), deck.shape());
//! # Ok::<(), keynote::KeynoteError>(())
//! ```
#![warn(missing_docs)]

mod error;
mod generation;
mod presentation;

pub use error::KeynoteError;
pub use generation::Generation;
pub use iwork_core::Limits;
pub use presentation::{open, open_bytes, open_bytes_with, open_with, Presentation};

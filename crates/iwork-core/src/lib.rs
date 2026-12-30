//! The iWork container and object-archive layer shared by Keynote, Pages and Numbers.
//!
//! - [`package`]: the document container (zip, nested `Index.zip`, or bundle folder).
//! - [`iwa`]: `.iwa` components: Snappy chunks, then a stream of archived objects.
//! - [`protobuf`]: a schema-less protobuf wire reader (ADR 0005).
//! - [`ObjectStore`]: every object of every component, by identifier.
//!
//! Every reader validates before it accepts and checks sizes against [`Limits`].
#![warn(missing_docs)]

mod error;
pub mod iwa;
mod limits;
mod object_store;
pub mod package;
pub mod protobuf;

pub use error::IworkError;
pub use limits::Limits;
pub use object_store::{ObjectStore, StoredObject};

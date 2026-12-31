//! Builders for synthetic test inputs: protobuf messages, IWA components, packages and
//! one-page PDF pictures.
//!
//! Tests never use third-party documents: they serialise the structures described in
//! `docs/format/` with these builders, so every test file is ours.

// Test-only builders: a failed write is a bug in the test, so they panic instead of
// returning errors.
#![allow(clippy::missing_panics_doc)]

mod iwa_writer;
mod locked_writer;
mod package_writer;
mod pdf_writer;
mod proto_writer;
mod zip_raw_writer;

pub use iwa_writer::{ArchiveSpec, IwaWriter};
pub use locked_writer::{locked_package, locked_package_09, Lock};
pub use package_writer::{gzip, zip_package};
pub use pdf_writer::one_page_pdf;
pub use proto_writer::ProtoWriter;

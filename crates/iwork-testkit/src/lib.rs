//! Builders for synthetic test inputs: protobuf messages, IWA components and packages.
//!
//! Tests never use third-party documents: they serialise the structures described in
//! `docs/format/` with these builders, so every test file is ours.

// Test-only builders: a failed write is a bug in the test, so they panic instead of
// returning errors.
#![allow(clippy::missing_panics_doc)]

mod iwa_writer;
mod package_writer;
mod proto_writer;

pub use iwa_writer::{ArchiveSpec, IwaWriter};
pub use package_writer::{gzip, zip_package};
pub use proto_writer::ProtoWriter;

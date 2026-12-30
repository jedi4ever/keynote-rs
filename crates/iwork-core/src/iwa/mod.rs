//! `.iwa` components: Snappy chunk framing, then a stream of archived objects.
//!
//! Layout facts and their sources: `docs/format/iwa.md`.

mod archive;
mod chunks;

pub use archive::{parse_archives, ArchiveMessage, ArchiveObject};
pub use chunks::decompress_component;

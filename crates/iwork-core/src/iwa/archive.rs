use std::ops::Range;

use crate::protobuf::{read_varint, Message};
use crate::{IworkError, Limits};

/// One archived object: `TSP.ArchiveInfo` plus its message payloads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchiveObject {
    /// Document-wide object identifier (`ArchiveInfo` field 1).
    pub identifier: u64,
    /// `should_merge` (field 3): the later messages patch the first.
    pub should_merge: bool,
    /// The messages (`ArchiveInfo` field 2), almost always exactly one.
    pub messages: Vec<ArchiveMessage>,
    /// Where the archive starts in the decompressed stream.
    pub offset: usize,
}

/// One message of an object (`TSP.MessageInfo`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchiveMessage {
    /// Registry type identifier (field 1).
    pub type_id: u32,
    /// Format version, e.g. `[1, 0, 5]` (field 2).
    pub versions: Vec<u32>,
    /// Payload position in the decompressed stream (length: field 3).
    pub payload: Range<usize>,
    /// Every object the payload references (field 5).
    pub object_references: Vec<u64>,
    /// Every `Data/` item the payload references (field 6).
    pub data_references: Vec<u64>,
}

/// Splits a decompressed component stream into objects.
///
/// Each archive is `varint L`, an `ArchiveInfo` of `L` bytes, then each message's payload.
///
/// # Errors
/// [`IworkError::BadArchive`] when any archive is truncated or does not validate;
/// [`IworkError::LimitExceeded`] above `limits.max_objects`.
pub fn parse_archives(name: &str, stream: &[u8], limits: &Limits) -> Result<Vec<ArchiveObject>, IworkError> {
    let mut objects = Vec::new();
    let mut pos = 0;
    while pos < stream.len() {
        let offset = pos;
        let object = parse_one(stream, &mut pos).ok_or_else(|| IworkError::BadArchive {
            component: name.to_owned(),
            offset,
        })?;
        objects.push(object);
        IworkError::check(
            "objects in one component",
            objects.len() as u64,
            limits.max_objects as u64,
        )?;
    }
    Ok(objects)
}

fn parse_one(stream: &[u8], pos: &mut usize) -> Option<ArchiveObject> {
    let offset = *pos;
    let info_len = usize::try_from(read_varint(stream, pos)?).ok()?;
    let info_end = pos.checked_add(info_len)?;
    let info = Message::parse(stream.get(*pos..info_end)?)?;
    *pos = info_end;
    let identifier = info.varint(1)?;
    let mut messages = Vec::new();
    for message_info in info.repeated_bytes(2) {
        let message_info = Message::parse(message_info)?;
        let type_id = u32::try_from(message_info.varint(1)?).ok()?;
        let length = usize::try_from(message_info.varint(3)?).ok()?;
        let end = pos.checked_add(length).filter(|end| *end <= stream.len())?;
        let versions = message_info
            .packed_varints(2)
            .into_iter()
            .map(u32::try_from)
            .collect::<Result<_, _>>()
            .ok()?;
        messages.push(ArchiveMessage {
            type_id,
            versions,
            payload: *pos..end,
            object_references: message_info.packed_varints(5),
            data_references: message_info.packed_varints(6),
        });
        *pos = end;
    }
    if messages.is_empty() {
        return None;
    }
    let should_merge = info.varint(3).is_some_and(|v| v != 0);
    Some(ArchiveObject {
        identifier,
        should_merge,
        messages,
        offset,
    })
}

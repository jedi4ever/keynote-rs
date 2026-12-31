//! The iWork '09 lock: records in the extra field of the zip's first central-directory entry
//! (`0x636d` = `iwpv` verifier, `0x636e` = `iwph` hint). The zip reader skips extra fields it
//! does not know, so they are read here from the directory itself.

use std::io::{Read, Seek, SeekFrom};

use super::lock::Verifier;

const END_RECORD: [u8; 4] = [0x50, 0x4b, 0x05, 0x06];
const CENTRAL_HEADER: [u8; 4] = [0x50, 0x4b, 0x01, 0x02];
/// End record (22 bytes) plus the longest zip comment.
const TAIL: u64 = 22 + 0xffff;
const VERIFIER_RECORD: u16 = 0x636d;
const HINT_RECORD: u16 = 0x636e;

/// The verifier and hint, when the zip carries an iWork '09 lock. Leaves `reader` at 0.
pub(crate) fn find(reader: &mut (impl Read + Seek + ?Sized)) -> Option<(Verifier, Option<String>)> {
    let found = records(reader);
    reader.seek(SeekFrom::Start(0)).ok()?;
    let extra = found?;
    let mut verifier = None;
    let mut hint = None;
    let mut rest = extra.as_slice();
    while rest.len() >= 4 {
        let id = u16::from_le_bytes([rest[0], rest[1]]);
        let size = usize::from(u16::from_le_bytes([rest[2], rest[3]]));
        let Some(body) = rest.get(4..4 + size) else {
            break;
        };
        match id {
            VERIFIER_RECORD => verifier = Verifier::from_iwpv1(body),
            HINT_RECORD if body.starts_with(b"iwph") => {
                hint = Some(String::from_utf8_lossy(&body[4..]).into_owned()).filter(|h| !h.is_empty());
            }
            _ => {}
        }
        rest = &rest[4 + size..];
    }
    Some((verifier?, hint))
}

/// The extra field of the first central-directory entry.
fn records(reader: &mut (impl Read + Seek + ?Sized)) -> Option<Vec<u8>> {
    let length = reader.seek(SeekFrom::End(0)).ok()?;
    let start = length.saturating_sub(TAIL);
    reader.seek(SeekFrom::Start(start)).ok()?;
    let mut tail = vec![0u8; usize::try_from(length - start).ok()?];
    reader.read_exact(&mut tail).ok()?;
    let at = tail.windows(4).rposition(|w| w == END_RECORD)?;
    let directory = tail.get(at + 16..at + 20)?;
    let directory = u64::from(u32::from_le_bytes(directory.try_into().ok()?));
    reader.seek(SeekFrom::Start(directory)).ok()?;
    let mut header = [0u8; 46];
    reader.read_exact(&mut header).ok()?;
    if header[..4] != CENTRAL_HEADER {
        return None;
    }
    let name = u64::from(u16::from_le_bytes([header[28], header[29]]));
    let extra = u16::from_le_bytes([header[30], header[31]]);
    reader.seek(SeekFrom::Current(i64::try_from(name).ok()?)).ok()?;
    let mut bytes = vec![0u8; usize::from(extra)];
    reader.read_exact(&mut bytes).ok()?;
    Some(bytes)
}

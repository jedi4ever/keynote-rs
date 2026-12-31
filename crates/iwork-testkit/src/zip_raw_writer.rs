//! A hand-written zip, for compression method numbers the zip writer does not know (the
//! iWork '09 password container uses `0x636b` and `0x636c`).

use std::io::Write;

/// `bytes` as a raw deflate stream (no zlib or gzip header), as inside a zip entry.
pub(crate) fn raw_deflate(bytes: &[u8]) -> Vec<u8> {
    let mut encoder = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::fast());
    encoder.write_all(bytes).expect("deflate");
    encoder.finish().expect("deflate finish")
}

pub(crate) fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = flate2::Crc::new();
    crc.update(bytes);
    crc.sum()
}

/// One entry of the zip.
pub(crate) struct ZipHeader<'a> {
    pub(crate) method: u16,
    pub(crate) crc: u32,
    pub(crate) stored: u32,
    pub(crate) size: u32,
    pub(crate) name: &'a str,
    pub(crate) offset: u32,
}

impl ZipHeader<'_> {
    fn common(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&20u16.to_le_bytes()); // version needed
        out.extend_from_slice(&0u16.to_le_bytes()); // flags
        out.extend_from_slice(&self.method.to_le_bytes());
        out.extend_from_slice(&[0; 4]); // time and date
        out.extend_from_slice(&self.crc.to_le_bytes());
        out.extend_from_slice(&self.stored.to_le_bytes());
        out.extend_from_slice(&self.size.to_le_bytes());
        out.extend_from_slice(&u16::try_from(self.name.len()).expect("name").to_le_bytes());
    }

    pub(crate) fn local(&self) -> Vec<u8> {
        let mut out = 0x0403_4b50u32.to_le_bytes().to_vec();
        self.common(&mut out);
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(self.name.as_bytes());
        out
    }

    pub(crate) fn central(&self, extra: &[u8]) -> Vec<u8> {
        let mut out = 0x0201_4b50u32.to_le_bytes().to_vec();
        out.extend_from_slice(&20u16.to_le_bytes()); // version made by
        self.common(&mut out);
        out.extend_from_slice(&u16::try_from(extra.len()).expect("extra").to_le_bytes());
        out.extend_from_slice(&[0; 10]); // comment length, disk, internal and external attributes
        out.extend_from_slice(&self.offset.to_le_bytes());
        out.extend_from_slice(self.name.as_bytes());
        out.extend_from_slice(extra);
        out
    }
}

/// `local` (headers and data) followed by the central directory and its end record.
pub(crate) fn finish_zip(mut local: Vec<u8>, central: &[u8], count: usize) -> Vec<u8> {
    let start = u32::try_from(local.len()).expect("offset");
    local.extend_from_slice(central);
    local.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
    local.extend_from_slice(&[0; 4]); // disk numbers
    let count = u16::try_from(count).expect("count");
    local.extend_from_slice(&count.to_le_bytes());
    local.extend_from_slice(&count.to_le_bytes());
    local.extend_from_slice(&u32::try_from(central.len()).expect("size").to_le_bytes());
    local.extend_from_slice(&start.to_le_bytes());
    local.extend_from_slice(&0u16.to_le_bytes());
    local
}

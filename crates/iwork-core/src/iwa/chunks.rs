use crate::{IworkError, Limits};

/// Decompresses a component file: chunks of `0x00`, a 24-bit little-endian length and one
/// raw Snappy block, concatenated (an object may straddle chunks).
///
/// # Errors
/// [`IworkError::UnsupportedCodec`] when the file does not start with a Snappy chunk
/// (LZFSE `bvx` blocks), [`IworkError::BadChunk`] for a truncated or undecodable chunk,
/// [`IworkError::LimitExceeded`] above `limits.max_component_bytes`.
pub fn decompress_component(name: &str, file: &[u8], limits: &Limits) -> Result<Vec<u8>, IworkError> {
    if let Some(&first) = file.first() {
        if first != 0 {
            let mut magic = [0u8; 4];
            let n = file.len().min(4);
            magic[..n].copy_from_slice(&file[..n]);
            return Err(IworkError::UnsupportedCodec {
                component: name.to_owned(),
                magic,
            });
        }
    }
    let mut out = Vec::new();
    let mut pos = 0;
    while pos < file.len() {
        let bad = || IworkError::BadChunk {
            component: name.to_owned(),
            offset: pos,
        };
        let header = file.get(pos..pos + 4).ok_or_else(bad)?;
        if header[0] != 0 {
            return Err(bad());
        }
        let length = usize::from(header[1]) | usize::from(header[2]) << 8 | usize::from(header[3]) << 16;
        let block = file.get(pos + 4..pos + 4 + length).ok_or_else(bad)?;
        let claimed = snap::raw::decompress_len(block).map_err(|_| bad())?;
        let total = out.len() as u64 + claimed as u64;
        IworkError::check("decompressed component size", total, limits.max_component_bytes)?;
        let start = out.len();
        out.resize(start + claimed, 0);
        let written = snap::raw::Decoder::new()
            .decompress(block, &mut out[start..])
            .map_err(|_| bad())?;
        if written != claimed {
            return Err(bad());
        }
        pos += 4 + length;
    }
    Ok(out)
}

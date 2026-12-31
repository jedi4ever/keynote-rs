//! The PNG writer for converted pictures: 8-bit samples, rows without filtering, and the
//! source's ICC colour profile in an `iCCP` chunk when it describes the PNG's pixels
//! (ADR 0035).

use std::io::Write;

/// The first bytes of every PNG file.
pub(crate) const PNG_SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";
/// The largest ICC profile carried over; bigger ones are dropped (real profiles are a few
/// hundred bytes to a few hundred kilobytes).
pub(crate) const MAX_PROFILE: usize = 4 << 20;
/// The ICC header's size: a profile is at least this long.
const ICC_HEADER: usize = 128;

/// `profile` when it is an ICC profile for PNG colour type `kind` (`RGB ` for colour,
/// `GRAY` for grey), as the PNG specification requires; else `None`.
pub(crate) fn matching_profile(profile: Option<Vec<u8>>, kind: u8) -> Option<Vec<u8>> {
    let profile = profile?;
    if profile.len() < ICC_HEADER || profile.len() > MAX_PROFILE || &profile[36..40] != b"acsp" {
        return None;
    }
    let wanted: &[u8] = if kind & 2 == 0 { b"GRAY" } else { b"RGB " };
    (&profile[16..20] == wanted).then_some(profile)
}

fn zlib<'a>(parts: impl Iterator<Item = (Option<u8>, &'a [u8])>) -> Vec<u8> {
    let mut zlib = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::fast());
    for (prefix, bytes) in parts {
        // Writing into a Vec cannot fail.
        if let Some(prefix) = prefix {
            let _ = zlib.write_all(&[prefix]);
        }
        let _ = zlib.write_all(bytes);
    }
    zlib.finish().unwrap_or_default()
}

/// A PNG file of 8-bit samples: signature, IHDR, iCCP when `profile` is given, one IDAT
/// (rows without filtering), IEND.
pub(crate) fn png(
    width: u32,
    height: u32,
    kind: u8,
    row: usize,
    pixels: &[u8],
    profile: Option<&[u8]>,
) -> Vec<u8> {
    let mut header = Vec::with_capacity(13);
    header.extend_from_slice(&width.to_be_bytes());
    header.extend_from_slice(&height.to_be_bytes());
    header.extend_from_slice(&[8, kind, 0, 0, 0]);
    let data = zlib(pixels.chunks_exact(row).map(|line| (Some(0), line)));
    // iCCP: a Latin-1 name, a zero byte, compression method 0, the deflated profile.
    let iccp = profile.map(|p| [&b"ICC Profile\0\0"[..], &zlib(std::iter::once((None, p)))].concat());
    let mut chunks: Vec<(&[u8; 4], &[u8])> = vec![(b"IHDR", header.as_slice())];
    if let Some(iccp) = &iccp {
        chunks.push((b"iCCP", iccp.as_slice()));
    }
    chunks.extend([(b"IDAT", data.as_slice()), (b"IEND", &[][..])]);
    let mut out = PNG_SIGNATURE.to_vec();
    for (name, body) in chunks {
        out.extend_from_slice(&u32::try_from(body.len()).unwrap_or(u32::MAX).to_be_bytes());
        let mut crc = flate2::Crc::new();
        crc.update(name);
        crc.update(body);
        out.extend_from_slice(name);
        out.extend_from_slice(body);
        out.extend_from_slice(&crc.sum().to_be_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn icc(space: [u8; 4]) -> Vec<u8> {
        let mut p = vec![0; 200];
        p[16..20].copy_from_slice(&space);
        p[36..40].copy_from_slice(b"acsp");
        p
    }

    #[test]
    fn a_profile_is_kept_only_for_pixels_it_describes() {
        assert!(matching_profile(Some(icc(*b"RGB ")), 2).is_some());
        assert!(matching_profile(Some(icc(*b"RGB ")), 6).is_some());
        assert!(matching_profile(Some(icc(*b"GRAY")), 0).is_some());
        assert!(matching_profile(Some(icc(*b"GRAY")), 2).is_none());
        assert!(matching_profile(Some(icc(*b"CMYK")), 2).is_none());
        assert!(matching_profile(Some(vec![0; 64]), 2).is_none());
        assert!(matching_profile(None, 2).is_none());
    }
}

//! Password-protected packages (ADR 0044; facts: `docs/format/package.md`, "Password-protected
//! packages"). A password gives a 16-byte AES key by PBKDF2-HMAC-SHA1; the key is right when
//! the stored check block decrypts (AES-128-CBC, no padding) to 32 bytes followed by their
//! SHA-256. Each encrypted entry is a 16-byte block, the IV, the PKCS#7-padded ciphertext and,
//! in iWork '13+ packages, 20 trailing bytes (not checked).

use aes::Aes128;
use cbc::cipher::block_padding::{NoPadding, Pkcs7};
use cbc::cipher::{BlockModeDecrypt, KeyIvInit};
use sha2::{Digest, Sha256};

use crate::IworkError;

/// How a password-protected package is laid out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProtectionScheme {
    /// iWork '09 (Keynote 2-5 era): the lock sits in the zip directory, entries use the
    /// compression methods `0x636b` (stored) and `0x636c` (deflated) before encryption.
    Iwork09,
    /// iWork '13 onwards: `.iwpv2` (and `.iwph`, the hint) at the top of the package.
    Iwork13,
}

/// What a locked package says about its lock.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Protection {
    /// The layout.
    pub scheme: ProtectionScheme,
    /// The password hint the author stored, if any (shown to whoever opens the file).
    pub hint: Option<String>,
}

/// PBKDF2 rounds above this are refused: the count comes from the file (Keynote stores
/// 4,000 in iWork '09 packages and 100,000 in current ones).
pub(crate) const MAX_ITERATIONS: u32 = 10_000_000;
/// The fixed PBKDF2 salt of iWork '09 packages.
const SALT_09: &[u8] = b"someSalt";
/// Trailing bytes after the ciphertext of an iWork '13+ entry.
pub(crate) const TRAILER_13: usize = 20;

/// The password verifier: PBKDF2 parameters and the encrypted check block.
#[derive(Debug, Clone)]
pub(crate) struct Verifier {
    iterations: u32,
    salt: Vec<u8>,
    iv: [u8; 16],
    check: [u8; 64],
}

impl Verifier {
    /// `.iwpv2`: version 2, format 1, iterations, salt (16), IV (16), check (64): 104 bytes.
    pub(crate) fn from_iwpv2(bytes: &[u8]) -> Option<Self> {
        if bytes.len() != 104 || bytes[..4] != [2, 0, 1, 0] {
            return None;
        }
        Some(Self {
            iterations: u32::from_le_bytes(bytes[4..8].try_into().ok()?),
            salt: bytes[8..24].to_vec(),
            iv: bytes[24..40].try_into().ok()?,
            check: bytes[40..104].try_into().ok()?,
        })
    }

    /// iWork '09 `iwpv` record: tag, version 1, format 1, iterations, IV (16), check (64).
    pub(crate) fn from_iwpv1(record: &[u8]) -> Option<Self> {
        if record.len() < 92 || record[..8] != *b"iwpv\x01\x00\x01\x00" {
            return None;
        }
        Some(Self {
            iterations: u32::from_le_bytes(record[8..12].try_into().ok()?),
            salt: SALT_09.to_vec(),
            iv: record[12..28].try_into().ok()?,
            check: record[28..92].try_into().ok()?,
        })
    }

    /// The AES key `password` gives, when it is the right one.
    pub(crate) fn key(&self, password: &str) -> Result<[u8; 16], IworkError> {
        IworkError::check(
            "password key iterations",
            u64::from(self.iterations),
            u64::from(MAX_ITERATIONS),
        )?;
        let key =
            pbkdf2::pbkdf2_hmac_array::<sha1::Sha1, 16>(password.as_bytes(), &self.salt, self.iterations);
        let mut block = self.check;
        let plain = cbc::Decryptor::<Aes128>::new(&key.into(), &self.iv.into())
            .decrypt_padded::<NoPadding>(&mut block)
            .map_err(|_| IworkError::WrongPassword)?;
        if Sha256::digest(&plain[..32]).as_slice() == &plain[32..64] {
            Ok(key)
        } else {
            Err(IworkError::WrongPassword)
        }
    }
}

/// The plain bytes of encrypted entry `name`: skip the first block, take the IV, decrypt the
/// rest without its `trailer` bytes.
pub(crate) fn decrypt_entry(
    key: &[u8; 16],
    name: &str,
    stored: &[u8],
    trailer: usize,
) -> Result<Vec<u8>, IworkError> {
    let bad = || IworkError::BadEncryptedEntry(name.to_owned());
    let end = stored.len().checked_sub(trailer).ok_or_else(bad)?;
    if end < 48 || (end - 32) % 16 != 0 {
        return Err(bad());
    }
    let iv: [u8; 16] = stored[16..32].try_into().map_err(|_| bad())?;
    cbc::Decryptor::<Aes128>::new(key.into(), &iv.into())
        .decrypt_padded_vec::<Pkcs7>(&stored[32..end])
        .map_err(|_| bad())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_verifier_needs_its_exact_size_and_version() {
        assert!(Verifier::from_iwpv2(&[0; 104]).is_none());
        let mut bytes = [0u8; 104];
        bytes[..4].copy_from_slice(&[2, 0, 1, 0]);
        assert!(Verifier::from_iwpv2(&bytes).is_some());
        assert!(Verifier::from_iwpv2(&bytes[..103]).is_none());
        assert!(Verifier::from_iwpv1(b"iwpv\x01\x00\x01\x00").is_none());
    }

    #[test]
    fn a_short_or_ragged_entry_does_not_decrypt() {
        let key = [0u8; 16];
        assert!(decrypt_entry(&key, "x", &[0; 40], 0).is_err());
        assert!(decrypt_entry(&key, "x", &[0; 50], 0).is_err());
        assert!(decrypt_entry(&key, "x", &[0; 10], 20).is_err());
    }
}

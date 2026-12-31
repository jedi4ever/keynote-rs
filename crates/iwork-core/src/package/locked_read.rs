//! Reading password-protected packages (ADR 0044): the lock found when the package is opened,
//! `unlock` with a password, and decrypting entries on read.

use std::io::Read;

use super::lock::{decrypt_entry, Protection, ProtectionScheme, Verifier, TRAILER_13};
use super::{Location, Package};
use crate::IworkError;

/// Entries an iWork '13+ locked package keeps unencrypted (seen in the public samples).
const PLAIN_13: [&str; 4] = [
    ".iwpv2",
    ".iwph",
    "Metadata/Properties.plist",
    "Metadata/DocumentIdentifier",
];
/// iWork '09 compression methods of encrypted entries: stored, deflated.
const STORED_09: u16 = 0x636b;
const DEFLATED_09: u16 = 0x636c;

/// A package's lock: what it says about itself, how to check a password, and the key once
/// unlocked.
pub(crate) struct LockState {
    pub(crate) protection: Protection,
    verifier: Option<Verifier>,
    /// Why the package cannot be unlocked even with the right password, if so.
    unsupported: Option<&'static str>,
    key: Option<[u8; 16]>,
}

impl LockState {
    pub(crate) fn iwork09(verifier: Verifier, hint: Option<String>) -> Self {
        Self {
            protection: Protection {
                scheme: ProtectionScheme::Iwork09,
                hint,
            },
            verifier: Some(verifier),
            unsupported: None,
            key: None,
        }
    }

    /// An iWork '13+ lock from the stored `.iwpv2` and `.iwph`; `nested` when the package
    /// keeps its objects in an `Index.zip`, which no locked sample shows.
    pub(crate) fn iwork13(iwpv2: &[u8], hint: Option<Vec<u8>>, nested: bool) -> Self {
        let verifier = Verifier::from_iwpv2(iwpv2);
        let unsupported = if verifier.is_none() {
            Some("a password verifier (.iwpv2) of an unknown kind")
        } else if nested {
            Some("a locked package with a nested Index.zip (no sample shows how it is encrypted)")
        } else {
            None
        };
        let hint = hint
            .map(|h| String::from_utf8_lossy(&h).into_owned())
            .filter(|h| !h.is_empty());
        Self {
            protection: Protection {
                scheme: ProtectionScheme::Iwork13,
                hint,
            },
            verifier,
            unsupported,
            key: None,
        }
    }
}

impl Package {
    /// An iWork '13+ lock: `.iwpv2` at the top (its objects are then not attached from a
    /// nested `Index.zip`, which a locked sample never shows).
    pub(super) fn find_lock(&mut self) -> Result<(), IworkError> {
        if self.lock.is_some() || !self.contains(".iwpv2") {
            return Ok(());
        }
        let verifier = self.read_stored(".iwpv2")?;
        let hint = if self.contains(".iwph") {
            Some(self.read_stored(".iwph")?)
        } else {
            None
        };
        let nested = self.contains("Index.zip");
        self.lock = Some(LockState::iwork13(&verifier, hint, nested));
        Ok(())
    }

    /// The package's password protection, if it has one (also after [`Self::unlock`]).
    #[must_use]
    pub fn protection(&self) -> Option<&Protection> {
        self.lock.as_ref().map(|l| &l.protection)
    }

    /// Whether every entry can be read: the package has no lock, or it was unlocked.
    #[must_use]
    pub fn is_unlocked(&self) -> bool {
        self.lock.as_ref().is_none_or(|l| l.key.is_some())
    }

    /// Unlocks a password-protected package; a package without a lock needs nothing.
    ///
    /// # Errors
    /// [`IworkError::WrongPassword`]; [`IworkError::LimitExceeded`] when the stored key
    /// iteration count is absurd; [`IworkError::UnsupportedProtection`] for locks no sample
    /// shows.
    pub fn unlock(&mut self, password: &str) -> Result<(), IworkError> {
        let Some(lock) = self.lock.as_mut() else {
            return Ok(());
        };
        if let Some(why) = lock.unsupported {
            return Err(IworkError::UnsupportedProtection(why.to_owned()));
        }
        let verifier = lock.verifier.as_ref().ok_or(IworkError::WrongPassword)?;
        lock.key = Some(verifier.key(password)?);
        Ok(())
    }

    /// Reads entry `name`, decrypting it when the lock encrypts it.
    pub(super) fn read_through_lock(&mut self, name: &str) -> Result<Vec<u8>, IworkError> {
        let Some(lock) = self.lock.as_ref() else {
            return self.read_stored(name);
        };
        let (scheme, key) = (lock.protection.scheme, lock.key);
        match scheme {
            ProtectionScheme::Iwork13 if PLAIN_13.contains(&name) => self.read_stored(name),
            ProtectionScheme::Iwork13 => {
                let key = key.ok_or_else(|| IworkError::Locked(name.to_owned()))?;
                let stored = self.read_stored(name)?;
                decrypt_entry(&key, name, &stored, TRAILER_13)
            }
            ProtectionScheme::Iwork09 => self.read_09(name, key),
        }
    }

    /// iWork '09: entries with the lock's own compression methods are encrypted.
    fn read_09(&mut self, name: &str, key: Option<[u8; 16]>) -> Result<Vec<u8>, IworkError> {
        let Some(Location::Outer(index)) = self.entries.get(name) else {
            return self.read_stored(name);
        };
        let index = *index;
        let outer = self
            .outer
            .as_mut()
            .ok_or_else(|| IworkError::EntryMissing(name.to_owned()))?;
        let (method, stored) = super::zip_entries::read_raw_entry(outer, index, &self.limits)?;
        if method != STORED_09 && method != DEFLATED_09 {
            return self.read_stored(name);
        }
        let key = key.ok_or_else(|| IworkError::Locked(name.to_owned()))?;
        let plain = decrypt_entry(&key, name, &stored, 0)?;
        if method == STORED_09 {
            return Ok(plain);
        }
        let mut bytes = Vec::new();
        flate2::read::DeflateDecoder::new(plain.as_slice())
            .take(self.limits.max_entry_bytes.saturating_add(1))
            .read_to_end(&mut bytes)
            .map_err(|_| IworkError::BadEncryptedEntry(name.to_owned()))?;
        IworkError::check("entry size", bytes.len() as u64, self.limits.max_entry_bytes)?;
        Ok(bytes)
    }
}

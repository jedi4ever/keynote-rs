//! Password-protected packages, laid out like the public samples described in
//! `docs/format/package.md` ("Password-protected packages", ADR 0044): AES-128-CBC with a key
//! from PBKDF2-HMAC-SHA1, a check block whose second half is the SHA-256 of its first.

use aes::Aes128;
use cbc::cipher::block_padding::{NoPadding, Pkcs7};
use cbc::cipher::{BlockModeEncrypt, KeyIvInit};
use sha2::{Digest, Sha256};

use crate::zip_package;

/// The password, hint and PBKDF2 iteration count of a locked test package.
#[derive(Debug, Clone, Copy)]
pub struct Lock<'a> {
    /// The password the package opens with.
    pub password: &'a str,
    /// The hint stored next to it, if any.
    pub hint: Option<&'a str>,
    /// PBKDF2 rounds (Keynote stores 100000; tests use few to stay fast).
    pub iterations: u32,
}

/// Entries an iWork '13+ locked package keeps unencrypted.
const PLAIN: [&str; 2] = ["Metadata/Properties.plist", "Metadata/DocumentIdentifier"];
const SALT_13: [u8; 16] = *b"salt-of-the-test";
/// The fixed salt of iWork '09 packages.
const SALT_09: &[u8] = b"someSalt";

fn key(lock: &Lock, salt: &[u8]) -> [u8; 16] {
    pbkdf2::pbkdf2_hmac_array::<sha1::Sha1, 16>(lock.password.as_bytes(), salt, lock.iterations)
}

fn encrypt(key: &[u8; 16], iv: &[u8; 16], plain: &[u8]) -> Vec<u8> {
    cbc::Encryptor::<Aes128>::new(key.into(), iv.into()).encrypt_padded_vec::<Pkcs7>(plain)
}

/// 32 bytes and their SHA-256, encrypted without padding: what a password is checked against.
fn check_block(key: &[u8; 16], iv: &[u8; 16]) -> Vec<u8> {
    let mut block: Vec<u8> = (0u8..32).map(|b| b.wrapping_mul(37)).collect();
    let digest = Sha256::digest(&block);
    block.extend_from_slice(&digest);
    cbc::Encryptor::<Aes128>::new(key.into(), iv.into()).encrypt_padded_vec::<NoPadding>(&block)
}

/// One encrypted entry: a 16-byte block, the IV, the ciphertext, then `trailer` bytes.
fn encrypted_entry(key: &[u8; 16], index: usize, plain: &[u8], trailer: usize) -> Vec<u8> {
    #[allow(clippy::cast_possible_truncation)] // test packages hold few entries
    let iv = [index as u8 ^ 0x5a; 16];
    let mut out = vec![0xa5; 16];
    out.extend_from_slice(&iv);
    out.extend(encrypt(key, &iv, plain));
    out.resize(out.len() + trailer, 0xee);
    out
}

/// An iWork '13+ locked zip: `.iwpv2` (and `.iwph` with a hint), every other entry
/// encrypted except the property list and the document identifier.
#[must_use]
pub fn locked_package(entries: &[(&str, &[u8])], lock: &Lock) -> Vec<u8> {
    let key = key(lock, &SALT_13);
    let iv = [7u8; 16];
    let mut verifier = Vec::with_capacity(104);
    verifier.extend_from_slice(&2u16.to_le_bytes());
    verifier.extend_from_slice(&1u16.to_le_bytes());
    verifier.extend_from_slice(&lock.iterations.to_le_bytes());
    verifier.extend_from_slice(&SALT_13);
    verifier.extend_from_slice(&iv);
    verifier.extend(check_block(&key, &iv));
    let mut stored: Vec<(String, Vec<u8>)> = entries
        .iter()
        .enumerate()
        .map(|(i, (name, bytes))| {
            let bytes = if PLAIN.contains(name) {
                bytes.to_vec()
            } else {
                encrypted_entry(&key, i, bytes, 20)
            };
            ((*name).to_owned(), bytes)
        })
        .collect();
    stored.push((".iwpv2".to_owned(), verifier));
    if let Some(hint) = lock.hint {
        stored.push((".iwph".to_owned(), hint.as_bytes().to_vec()));
    }
    let borrowed: Vec<(&str, &[u8])> = stored.iter().map(|(n, b)| (n.as_str(), b.as_slice())).collect();
    zip_package(&borrowed, true)
}

/// The `iwpv` / `iwph` / `iwuu` records iWork '09 keeps in the first central-directory entry.
fn records_09(lock: &Lock, key: &[u8; 16]) -> Vec<u8> {
    let iv = [9u8; 16];
    let mut verifier = b"iwpv".to_vec();
    verifier.extend_from_slice(&1u16.to_le_bytes());
    verifier.extend_from_slice(&1u16.to_le_bytes());
    verifier.extend_from_slice(&lock.iterations.to_le_bytes());
    verifier.extend_from_slice(&iv);
    verifier.extend(check_block(key, &iv));
    verifier.extend_from_slice(&[0; 16]);
    let mut records = Vec::new();
    let mut record = |id: u16, body: &[u8]| {
        records.extend_from_slice(&id.to_le_bytes());
        records.extend_from_slice(&u16::try_from(body.len()).expect("record").to_le_bytes());
        records.extend_from_slice(body);
    };
    record(0x636d, &verifier);
    if let Some(hint) = lock.hint {
        record(0x636e, &[b"iwph".as_slice(), hint.as_bytes()].concat());
    }
    record(0x636f, b"iwuu00000000-0000-0000-0000-000000000000");
    records
}

/// An iWork '09 locked zip: every entry encrypted, `(name, bytes, deflate)` deflated before
/// encryption when `deflate` (method `0x636c`), else stored (`0x636b`).
#[must_use]
pub fn locked_package_09(entries: &[(&str, &[u8], bool)], lock: &Lock) -> Vec<u8> {
    let key = key(lock, SALT_09);
    let mut zip = Vec::new();
    let mut central = Vec::new();
    for (i, (name, bytes, deflate)) in entries.iter().enumerate() {
        let plain = if *deflate {
            crate::zip_raw_writer::raw_deflate(bytes)
        } else {
            bytes.to_vec()
        };
        let data = encrypted_entry(&key, i, &plain, 0);
        let method: u16 = if *deflate { 0x636c } else { 0x636b };
        let extra = if i == 0 {
            records_09(lock, &key)
        } else {
            Vec::new()
        };
        let header = crate::zip_raw_writer::ZipHeader {
            method,
            crc: crate::zip_raw_writer::crc32(&data),
            stored: u32::try_from(data.len()).expect("size"),
            size: u32::try_from(bytes.len()).expect("size"),
            name,
            offset: u32::try_from(zip.len()).expect("offset"),
        };
        zip.extend(header.local());
        zip.extend_from_slice(&data);
        central.extend(header.central(&extra));
    }
    crate::zip_raw_writer::finish_zip(zip, &central, entries.len())
}

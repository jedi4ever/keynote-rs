# Package container

| Fact | Source |
| --- | --- |
| Keynote 1 stores `presentation.apxl` (APXL XML) | TN2067; corpus: 2/2 files in dir 1 |
| Keynote 2 to 5 store `index.apxl`, often gzipped as `index.apxl.gz` | unfair-codec-keynote docs; corpus: 162/162 files in dirs 2-5, 1 in dir 6 |
| Keynote 6+ store `Index/*.iwa`; early versions nest them in `Index.zip` | cupertino §2; corpus: 24 dir-6 bundles use `Index.zip` |
| A zipped bundle may wrap everything in one top folder (`Talk.key/...`) | cupertino §2 |
| An `.iwph` entry marks an encrypted package; `.iwpv2` marks it also without a hint (see below) | cupertino §2; numbers-parser fixtures |
| Container shapes in the corpus: zip (dirs 1, 5-9), bundle folder (dirs 2-4, 6) | corpus: `kn info` on 286 files |

Entry names are normalised to `/` paths from the document root; `__MACOSX/` copies are
skipped; one wrapping folder is removed only when a root file appears after removing it.

## Password-protected packages

ADR 0044. No public Keynote deck with a password exists; both layouts below were worked out
on public Pages and Numbers samples whose passwords their projects state, and proven end to
end there (every entry decrypts, the objects decode). That Keynote packages are locked the
same way is inferred: the three apps share the container and the password command
(coverage deck 89).

| Fact | Source |
| --- | --- |
| iWork '13+: `.iwpv2` at the top of the package, 104 bytes: u16 version 2, u16 format 1, u32 PBKDF2 iterations, 16-byte salt, 16-byte IV, 64-byte check block (little-endian) | numbers-parser test fixtures `encrypted.numbers`, `encrypted-non-latin.numbers` (MIT; passwords `s3cr3t` and `秘密` stated in its `tests/test_encrypted.py`): 100,000 iterations; field layout as in obriensp/iWorkFileFormat (MIT) |
| `.iwph` is the password hint as UTF-8 text; a package locked without a hint has none, so `.iwpv2` is what marks the lock | same samples (`s3cr3t`, `It is "秘密"`); numbers-parser's `encrypted-broken.numbers` holds only `.iwph`; iwork-rs README (no `.iwph` without a hint) |
| The key is 16 bytes of PBKDF2-HMAC-SHA1 over the password's UTF-8 bytes with the stored salt and iteration count; the right key decrypts the check block (AES-128-CBC, stored IV, no padding) to 32 bytes followed by their SHA-256 | the three samples: true with the stated password, false with any other (worked out on the files; the scheme names come from the obriensp notes) |
| An encrypted entry is a 16-byte block (meaning unknown, not checked), the IV, the AES-128-CBC ciphertext with PKCS#7 padding and, in iWork '13+, 20 trailing bytes (not an HMAC-SHA1 of the obvious inputs; not checked) | numbers-parser samples: all 42 entries decrypt and pad correctly, the decrypted `.iwa` components give 626 objects with no damaged component; obriensp `NSData+IWCrypto.m` reads it the same way (IV first, first decrypted block dropped, last 20 bytes skipped) |
| iWork '13+ keeps `.iwpv2`, `.iwph`, `Metadata/Properties.plist` and `Metadata/DocumentIdentifier` plain; every other entry is encrypted (also `Metadata/BuildVersionHistory.plist`); the previews are gone | numbers-parser samples; `Data/` files encrypted too per the iwork-rs README (no sample has `Data/`: inferred) |
| iWork '09: the lock sits in the extra field of the zip's first central-directory entry: record `0x636d` = `iwpv`, u16 1, u16 1, u32 iterations (4,000), 16-byte IV, 64-byte check block, 16 more bytes (unknown); `0x636e` = `iwph` + hint; `0x636f` = `iwuu` + the document's UUID. The PBKDF2 salt is the fixed 8 bytes `someSalt` | Apache Tika's `testPagesPwdProtected.pages` (Apache-2.0; password `tika` stated in its `IWorkParserTest`); the fixed salt from openwall john's `iwork2john.py` (permissive licence), then checked on the sample |
| iWork '09 encrypted entries carry compression method `0x636b` (stored before encryption) or `0x636c` (raw deflate before encryption); the zip CRC is that of the stored, encrypted bytes | same Tika sample: `buildVersionHistory.plist` (`0x636b`) decrypts to its 378 bytes, `index.xml` (`0x636c`) inflates to 455,963 bytes, its stored size |
| A locked iWork '13 package with a nested `Index.zip` (Keynote 6.0-6.2) | no sample: refused with "not supported" rather than guessed |

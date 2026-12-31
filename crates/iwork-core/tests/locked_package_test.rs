//! Password-protected packages (ADR 0044): detected with their hint, refused while locked,
//! read after `unlock` with the right password. Built with the test kit, laid out like the
//! public samples in `docs/format/package.md`.

use iwork_core::package::{Package, ProtectionScheme};
use iwork_core::{IworkError, Limits};
use iwork_testkit::{locked_package, locked_package_09, zip_package, Lock};

const LOCK: Lock = Lock {
    password: "s3cr3t",
    hint: Some("the usual"),
    iterations: 1000,
};

fn modern() -> Package {
    let entries: [(&str, &[u8]); 3] = [
        ("Index/Document.iwa", b"the document objects"),
        ("Data/picture.png", b"picture bytes"),
        ("Metadata/Properties.plist", b"plain property list"),
    ];
    Package::from_bytes(locked_package(&entries, &LOCK), &Limits::default()).unwrap()
}

#[test]
fn a_modern_locked_package_names_its_scheme_and_hint() {
    let package = modern();
    let protection = package.protection().expect("locked");
    assert_eq!(protection.scheme, ProtectionScheme::Iwork13);
    assert_eq!(protection.hint.as_deref(), Some("the usual"));
    assert!(!package.is_unlocked());
}

#[test]
fn a_locked_entry_is_refused_until_unlocked() {
    let mut package = modern();
    assert!(matches!(
        package.read("Index/Document.iwa"),
        Err(IworkError::Locked(_))
    ));
    assert_eq!(
        package.read("Metadata/Properties.plist").unwrap(),
        b"plain property list"
    );
}

#[test]
fn the_wrong_password_is_refused() {
    let mut package = modern();
    assert_eq!(package.unlock("guess"), Err(IworkError::WrongPassword));
    assert!(!package.is_unlocked());
}

#[test]
fn the_right_password_decrypts_every_entry() {
    let mut package = modern();
    package.unlock("s3cr3t").unwrap();
    assert!(package.is_unlocked());
    assert_eq!(
        package.read("Index/Document.iwa").unwrap(),
        b"the document objects"
    );
    assert_eq!(package.read("Data/picture.png").unwrap(), b"picture bytes");
    assert_eq!(
        package.read("Metadata/Properties.plist").unwrap(),
        b"plain property list"
    );
}

#[test]
fn a_password_is_taken_as_utf_8() {
    let lock = Lock {
        password: "秘密",
        hint: None,
        iterations: 500,
    };
    let bytes = locked_package(&[("Index/Document.iwa", b"x".as_slice())], &lock);
    let mut package = Package::from_bytes(bytes, &Limits::default()).unwrap();
    assert_eq!(package.protection().unwrap().hint, None);
    package.unlock("秘密").unwrap();
    assert_eq!(package.read("Index/Document.iwa").unwrap(), b"x");
}

#[test]
fn an_iwork_09_locked_package_keeps_its_lock_in_the_zip_directory() {
    let xml = b"<key:presentation/>".repeat(40);
    let entries: [(&str, &[u8], bool); 2] = [
        ("buildVersionHistory.plist", b"<plist/>", false),
        ("index.apxl", &xml, true),
    ];
    let lock = Lock {
        password: "tika",
        hint: Some("tika"),
        iterations: 4000,
    };
    let mut package = Package::from_bytes(locked_package_09(&entries, &lock), &Limits::default()).unwrap();
    let protection = package.protection().expect("locked");
    assert_eq!(protection.scheme, ProtectionScheme::Iwork09);
    assert_eq!(protection.hint.as_deref(), Some("tika"));
    assert!(matches!(package.read("index.apxl"), Err(IworkError::Locked(_))));
    assert_eq!(package.unlock("Tika"), Err(IworkError::WrongPassword));
    package.unlock("tika").unwrap();
    assert_eq!(package.read("index.apxl").unwrap(), xml);
    assert_eq!(package.read("buildVersionHistory.plist").unwrap(), b"<plist/>");
}

#[test]
fn an_absurd_iteration_count_is_refused_before_deriving() {
    let mut verifier = [0u8; 104];
    verifier[..8].copy_from_slice(&[2, 0, 1, 0, 0, 0x28, 0x6b, 0xee]);
    let bytes = zip_package(
        &[("Index/Document.iwa", b"x".as_slice()), (".iwpv2", &verifier)],
        false,
    );
    let mut package = Package::from_bytes(bytes, &Limits::default()).unwrap();
    assert!(package.protection().is_some());
    assert!(matches!(
        package.unlock("p"),
        Err(IworkError::LimitExceeded { .. })
    ));
}

#[test]
fn an_unlocked_package_needs_no_password() {
    let bytes = zip_package(&[("Index/Document.iwa", b"x".as_slice())], false);
    let mut package = Package::from_bytes(bytes, &Limits::default()).unwrap();
    assert!(package.protection().is_none());
    assert!(package.unlock("anything").is_ok());
    assert_eq!(package.read("Index/Document.iwa").unwrap(), b"x");
}

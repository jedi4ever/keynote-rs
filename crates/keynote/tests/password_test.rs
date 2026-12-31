//! Password-protected decks (ADR 0044): refused with their hint, opened with the password.

use iwork_testkit::{
    locked_package, locked_package_09, zip_package, ArchiveSpec, IwaWriter, Lock, ProtoWriter,
};
use keynote::{open_bytes, open_bytes_with_password, KeynoteError};

const LOCK: Lock = Lock {
    password: "s3cr3t",
    hint: Some("the usual"),
    iterations: 1000,
};

fn reference(id: u64) -> ProtoWriter {
    let mut r = ProtoWriter::new();
    r.varint(1, id);
    r
}

/// Document 1 -> show 2 -> two slide nodes -> two slides.
fn document() -> Vec<u8> {
    let mut w = IwaWriter::new();
    let mut add = |id: u64, type_id: u32, payload: &ProtoWriter| {
        w.object(&ArchiveSpec {
            identifier: id,
            messages: vec![(type_id, payload.finish())],
            references: vec![],
        });
    };
    add(1, 1, ProtoWriter::new().message(2, &reference(2)));
    let mut tree = ProtoWriter::new();
    tree.message(2, &reference(3)).message(2, &reference(4));
    add(2, 2, ProtoWriter::new().message(3, &tree));
    add(3, 4, ProtoWriter::new().message(2, &reference(10)));
    add(4, 4, ProtoWriter::new().message(2, &reference(11)));
    add(10, 5, &ProtoWriter::new());
    add(11, 5, &ProtoWriter::new());
    w.finish()
}

#[test]
fn a_locked_deck_is_refused_with_its_hint() {
    let bytes = locked_package(&[("Index/Document.iwa", &document())], &LOCK);
    let error = open_bytes(bytes).err().expect("locked");
    assert_eq!(
        error,
        KeynoteError::PasswordProtected {
            hint: Some("the usual".into())
        }
    );
    assert!(error.to_string().contains("password protected"), "{error}");
    assert!(error.to_string().contains("the usual"), "{error}");
}

#[test]
fn a_lock_without_a_hint_is_still_found() {
    let lock = Lock { hint: None, ..LOCK };
    let bytes = locked_package(&[("Index/Document.iwa", &document())], &lock);
    assert_eq!(
        open_bytes(bytes).err(),
        Some(KeynoteError::PasswordProtected { hint: None })
    );
}

#[test]
fn the_password_opens_a_locked_keynote_6_deck() {
    let bytes = locked_package(&[("Index/Document.iwa", &document())], &LOCK);
    let deck = open_bytes_with_password(bytes, "s3cr3t").unwrap();
    assert_eq!(deck.slides().len(), 2);
}

#[test]
fn a_wrong_password_says_so() {
    let bytes = locked_package(&[("Index/Document.iwa", &document())], &LOCK);
    assert_eq!(
        open_bytes_with_password(bytes, "nope").err(),
        Some(KeynoteError::WrongPassword)
    );
}

#[test]
fn the_password_opens_a_locked_keynote_2_5_deck() {
    let xml = br#"<key:presentation xmlns:key="k" xmlns:sfa="a"><key:slide-list>
      <key:slide sfa:ID="s1"/><key:slide sfa:ID="s2"/><key:slide sfa:ID="s3"/>
      </key:slide-list></key:presentation>"#;
    let lock = Lock {
        password: "tika",
        hint: Some("tika"),
        iterations: 4000,
    };
    let bytes = locked_package_09(&[("index.apxl", xml, true)], &lock);
    assert_eq!(
        open_bytes(bytes.clone()).err(),
        Some(KeynoteError::PasswordProtected {
            hint: Some("tika".into())
        })
    );
    let deck = open_bytes_with_password(bytes, "tika").unwrap();
    assert_eq!(deck.slides().len(), 3);
}

#[test]
fn an_unlocked_deck_opens_with_any_password() {
    let bytes = zip_package(&[("Index/Document.iwa", &document())], false);
    assert_eq!(
        open_bytes_with_password(bytes, "ignored").unwrap().slides().len(),
        2
    );
}

#[test]
fn a_bare_hint_without_a_verifier_still_means_locked() {
    let locked = zip_package(&[("Index/Document.iwa", b"x".as_slice()), (".iwph", b"x")], false);
    assert_eq!(
        open_bytes(locked).err(),
        Some(KeynoteError::PasswordProtected { hint: None })
    );
}

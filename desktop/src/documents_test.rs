use std::io::Read;
use std::path::Path;

use super::*;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("keynote-desktop-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn a_granted_file_is_listed_once_and_read_once() {
    let dir = scratch("file");
    let deck = dir.join("talk.key");
    std::fs::write(&deck, b"PK\x03\x04 not really").unwrap();
    let docs = OpenedDocuments::default();
    assert!(docs.grant(&deck));
    let listed = docs.take();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].name, "talk.key");
    assert!(docs.take().is_empty(), "listed once");
    assert!(docs.has_unread());
    let (name, bytes) = docs.read(listed[0].id).unwrap();
    assert_eq!(name, "talk.key");
    assert_eq!(bytes, b"PK\x03\x04 not really");
    assert!(!docs.has_unread());
    assert!(docs.read(listed[0].id).is_err(), "read once");
}

#[test]
fn unknown_ids_and_missing_paths_are_refused() {
    let docs = OpenedDocuments::default();
    assert!(docs.read(7).is_err());
    assert!(!docs.grant(Path::new("/no/such/deck.key")));
    assert_eq!(docs.take(), []);
}

#[test]
fn a_package_folder_is_handed_out_as_a_zip() {
    let dir = scratch("package");
    let package = dir.join("old.key");
    std::fs::create_dir_all(package.join("Contents")).unwrap();
    std::fs::write(package.join("index.apxl"), b"<xml/>").unwrap();
    std::fs::write(package.join("Contents/PkgInfo"), b"????????").unwrap();
    let docs = OpenedDocuments::default();
    assert!(docs.grant(&package));
    let id = docs.take()[0].id;
    let (name, bytes) = docs.read(id).unwrap();
    assert_eq!(name, "old.key");
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut apxl = String::new();
    archive
        .by_name("old.key/index.apxl")
        .unwrap()
        .read_to_string(&mut apxl)
        .unwrap();
    assert_eq!(apxl, "<xml/>");
    assert!(archive.by_name("old.key/Contents/PkgInfo").is_ok());
}

#[test]
fn display_names_are_what_the_player_accepts() {
    assert_eq!(display_name(Path::new("/a/b/talk.key")), "talk.key");
    assert_eq!(display_name(Path::new("ta\u{7}lk.key")), "talk.key");
    #[cfg(unix)] // a backslash is a separator on Windows, a name character elsewhere
    assert_eq!(display_name(Path::new("/a/b/ta\\lk.key")), "talk.key");
    assert_eq!(display_name(Path::new("/")), "deck.key");
    let long = format!("/{}.key", "x".repeat(400));
    assert_eq!(display_name(Path::new(&long)).chars().count(), MAX_NAME_CHARS);
}

use std::io::Read;

use super::*;

fn package(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("keynote-zip-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let root = dir.join("deck.key");
    std::fs::create_dir_all(root.join("Data/sub")).unwrap();
    std::fs::write(root.join("index.apxl.gz"), b"gz").unwrap();
    std::fs::write(root.join("Data/a.png"), b"png").unwrap();
    std::fs::write(root.join("Data/sub/b.mov"), b"movie").unwrap();
    root
}

#[test]
fn files_are_listed_under_one_top_folder_sorted() {
    let root = package("list");
    let names: Vec<String> = package_files(&root, &PackageLimits::default())
        .unwrap()
        .into_iter()
        .map(|(_, n)| n)
        .collect();
    assert_eq!(
        names,
        [
            "deck.key/Data/a.png",
            "deck.key/Data/sub/b.mov",
            "deck.key/index.apxl.gz"
        ]
    );
}

#[test]
fn the_zip_holds_every_file_stored() {
    let root = package("zip");
    let bytes = zip_folder(&root, &PackageLimits::default()).unwrap();
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    assert_eq!(archive.len(), 3);
    let mut file = archive.by_name("deck.key/Data/sub/b.mov").unwrap();
    assert_eq!(file.compression(), CompressionMethod::Stored);
    let mut text = String::new();
    file.read_to_string(&mut text).unwrap();
    assert_eq!(text, "movie");
}

#[test]
fn caps_stop_the_walk() {
    let root = package("caps");
    let few_bytes = PackageLimits {
        max_bytes: 9,
        ..PackageLimits::default()
    };
    assert!(package_files(&root, &few_bytes).unwrap_err().contains("bytes"));
    let few_files = PackageLimits {
        max_files: 2,
        ..PackageLimits::default()
    };
    assert!(package_files(&root, &few_files).unwrap_err().contains("files"));
    let shallow = PackageLimits {
        max_depth: 1,
        ..PackageLimits::default()
    };
    assert!(package_files(&root, &shallow).unwrap_err().contains("nested"));
    let exact = PackageLimits {
        max_bytes: 10,
        max_files: 3,
        max_depth: 2,
    };
    assert_eq!(package_files(&root, &exact).unwrap().len(), 3);
}

#[cfg(unix)]
#[test]
fn symbolic_links_are_not_followed() {
    let root = package("links");
    let outside = root.parent().unwrap().join("secret.txt");
    std::fs::write(&outside, b"not part of the deck").unwrap();
    std::os::unix::fs::symlink(&outside, root.join("link.txt")).unwrap();
    std::os::unix::fs::symlink(root.parent().unwrap(), root.join("loop")).unwrap();
    let names: Vec<String> = package_files(&root, &PackageLimits::default())
        .unwrap()
        .into_iter()
        .map(|(_, n)| n)
        .collect();
    assert_eq!(names.len(), 3, "{names:?}");
}

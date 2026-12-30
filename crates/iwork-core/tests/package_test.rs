use iwork_core::package::{ContainerShape, Package};
use iwork_core::{IworkError, Limits};
use iwork_testkit::zip_package;

fn names(package: &Package) -> Vec<String> {
    package.names().map(str::to_owned).collect()
}

#[test]
fn reads_a_flat_zip() {
    let bytes = zip_package(&[("Index/Document.iwa", b"doc"), ("Data/a.png", b"png")], false);
    let mut package = Package::from_bytes(bytes, &Limits::default()).unwrap();
    assert_eq!(package.shape(), ContainerShape::Zip);
    assert_eq!(names(&package), vec!["Data/a.png", "Index/Document.iwa"]);
    assert_eq!(package.read("Index/Document.iwa").unwrap(), b"doc");
}

#[test]
fn strips_one_common_top_level_folder() {
    let bytes = zip_package(
        &[
            ("Talk.key/Index/Document.iwa", b"doc"),
            ("Talk.key/preview.jpg", b"j"),
        ],
        true,
    );
    let mut package = Package::from_bytes(bytes, &Limits::default()).unwrap();
    assert_eq!(names(&package), vec!["Index/Document.iwa", "preview.jpg"]);
    assert_eq!(package.read("preview.jpg").unwrap(), b"j");
}

#[test]
fn opens_a_nested_index_zip() {
    let inner = zip_package(
        &[("Index/Document.iwa", b"doc"), ("Index/Slide.iwa", b"s")],
        false,
    );
    let bytes = zip_package(&[("Index.zip", &inner), ("Data/a.png", b"png")], false);
    let mut package = Package::from_bytes(bytes, &Limits::default()).unwrap();
    assert_eq!(package.shape(), ContainerShape::ZipWithIndexZip);
    assert_eq!(
        names(&package),
        vec!["Data/a.png", "Index/Document.iwa", "Index/Slide.iwa"]
    );
    assert_eq!(package.read("Index/Slide.iwa").unwrap(), b"s");
}

#[test]
fn opens_a_bundle_folder_with_index_zip() {
    let dir = std::env::temp_dir().join(format!("iwork-bundle-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("Data")).unwrap();
    std::fs::write(dir.join("Data/a.png"), b"png").unwrap();
    std::fs::write(
        dir.join("Index.zip"),
        zip_package(&[("Index/Document.iwa", b"doc")], false),
    )
    .unwrap();
    let mut package = Package::open(&dir, &Limits::default()).unwrap();
    assert_eq!(package.shape(), ContainerShape::BundleWithIndexZip);
    assert_eq!(names(&package), vec!["Data/a.png", "Index/Document.iwa"]);
    assert_eq!(package.read("Data/a.png").unwrap(), b"png");
    assert_eq!(package.read("Index/Document.iwa").unwrap(), b"doc");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn missing_entries_and_non_zips_are_errors() {
    let mut package = Package::from_bytes(zip_package(&[("a", b"1")], false), &Limits::default()).unwrap();
    assert!(matches!(package.read("b"), Err(IworkError::EntryMissing(_))));
    assert!(matches!(
        Package::from_bytes(b"not a zip".to_vec(), &Limits::default()),
        Err(IworkError::NotAPackage(_))
    ));
}

#[test]
fn refuses_entries_over_the_size_limit() {
    let bytes = zip_package(&[("big", &[0u8; 100])], true);
    let limits = Limits {
        max_entry_bytes: 10,
        ..Limits::default()
    };
    let mut package = Package::from_bytes(bytes, &limits).unwrap();
    assert!(matches!(
        package.read("big"),
        Err(IworkError::LimitExceeded { .. })
    ));
}

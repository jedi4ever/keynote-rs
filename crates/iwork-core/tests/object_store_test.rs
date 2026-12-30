use iwork_core::package::Package;
use iwork_core::{Limits, ObjectStore};
use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};

fn package() -> Package {
    let mut document = IwaWriter::new();
    document.object(&ArchiveSpec {
        identifier: 1,
        messages: vec![(1, vec![])],
        references: vec![5],
    });
    let mut slide = IwaWriter::new();
    let text = ProtoWriter::new().string(3, "Title").finish();
    slide.object(&ArchiveSpec {
        identifier: 5,
        messages: vec![(5, vec![])],
        references: vec![],
    });
    slide.object(&ArchiveSpec {
        identifier: 6,
        messages: vec![(2001, text)],
        references: vec![],
    });
    let bytes = zip_package(
        &[
            ("Index/Document.iwa", &document.finish()),
            ("Index/Slide-5.iwa", &slide.finish()),
            ("Index/OperationStorage.iwa", b"bvxn...."),
            ("Data/x.png", b"png"),
        ],
        false,
    );
    Package::from_bytes(bytes, &Limits::default()).unwrap()
}

#[test]
fn indexes_objects_across_components() {
    let store = ObjectStore::load(&mut package(), &Limits::default()).unwrap();
    assert_eq!(store.len(), 3);
    let slide = store.get(5).expect("object 5");
    assert_eq!(slide.component, "Index/Slide-5.iwa");
    assert_eq!(slide.type_id(), Some(5));
    let text = store.get(6).unwrap();
    assert_eq!(text.message(0).and_then(|m| m.string(3)), Some("Title"));
    assert_eq!(store.ids_of_type(2001).collect::<Vec<_>>(), vec![6]);
}

#[test]
fn keeps_unsupported_components_as_opaque() {
    let store = ObjectStore::load(&mut package(), &Limits::default()).unwrap();
    assert_eq!(store.opaque_components(), ["Index/OperationStorage.iwa"]);
}

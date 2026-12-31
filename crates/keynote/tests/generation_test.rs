use iwork_core::package::ContainerShape;
use iwork_testkit::{gzip, zip_package, ArchiveSpec, IwaWriter};
use keynote::{open_bytes, Generation, KeynoteError};

const APXL1: &[u8] = b"<?xml version=\"1.0\"?><presentation version=\"36\"/>";
const APXL2: &[u8] = b"<?xml version=\"1.0\"?><key:presentation xmlns:key=\"urn:k\"/>";

fn iwa_document() -> Vec<u8> {
    let mut writer = IwaWriter::new();
    writer.object(&ArchiveSpec {
        identifier: 1,
        messages: vec![(1, vec![])],
        references: vec![],
    });
    writer.finish()
}

#[test]
fn detects_keynote_1_from_presentation_apxl() {
    let deck = open_bytes(zip_package(&[("presentation.apxl", APXL1)], true)).unwrap();
    assert_eq!(deck.generation(), Generation::Apxl1);
    assert_eq!(deck.apxl(), Some(APXL1));
}

#[test]
fn detects_keynote_2_to_5_and_unzips_gzipped_xml() {
    let deck = open_bytes(zip_package(&[("Old.key/index.apxl.gz", &gzip(APXL2))], false)).unwrap();
    assert_eq!(deck.generation(), Generation::Apxl2);
    assert_eq!(deck.apxl(), Some(APXL2));
}

#[test]
fn detects_iwa_in_a_nested_index_zip() {
    let inner = zip_package(&[("Index/Document.iwa", &iwa_document())], false);
    let deck = open_bytes(zip_package(&[("Index.zip", &inner)], false)).unwrap();
    assert_eq!(deck.generation(), Generation::Iwa);
    assert_eq!(deck.shape(), ContainerShape::ZipWithIndexZip);
    assert_eq!(deck.objects().map(iwork_core::ObjectStore::len), Some(1));
}

#[test]
fn refuses_other_iwork_documents() {
    let pages = zip_package(&[("index.xml", b"<sl:document/>")], false);
    assert!(matches!(open_bytes(pages), Err(KeynoteError::NotKeynote(_))));
}

#[test]
fn refuses_password_protected_packages() {
    let locked = zip_package(&[("Index/Document.iwa", b"x"), (".iwph", b"x")], false);
    assert!(matches!(
        open_bytes(locked),
        Err(KeynoteError::PasswordProtected { .. })
    ));
}

//! Document facts next to the show settings (ADR 0044): the format version, the builds of
//! Keynote that saved the file, Keynote 1's application and time stamp, Keynote 6+'s
//! language and locale.

use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};
use keynote::{open_bytes, DocumentFacts};

const HISTORY: &[u8] = br#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><array><string>local build-Oct 16 2012</string><string>M9.0-6194-2</string></array></plist>"#;

#[test]
fn keynote_2_5_names_its_format_version_and_build_history() {
    let xml = br#"<key:presentation xmlns:key="k" xmlns:sfa="a" key:version="92008102400"><key:slide-list/></key:presentation>"#;
    let bytes = zip_package(
        &[("index.apxl", xml), ("buildVersionHistory.plist", HISTORY)],
        false,
    );
    assert_eq!(
        open_bytes(bytes).unwrap().facts(),
        &DocumentFacts {
            format_version: Some("92008102400".into()),
            build_history: vec!["local build-Oct 16 2012".into(), "M9.0-6194-2".into()],
            ..DocumentFacts::default()
        }
    );
}

#[test]
fn keynote_1_names_the_application_and_its_time_stamp() {
    let xml = br#"<presentation version="36"><metadata><application-name>Keynote</application-name>
      <application-version>92</application-version><time-stamp>1970-01-03 02:33:54 +0100</time-stamp>
      </metadata><slide-list/></presentation>"#;
    let deck = open_bytes(zip_package(&[("presentation.apxl", xml)], false)).unwrap();
    assert_eq!(deck.facts().application.as_deref(), Some("Keynote 92"));
    assert_eq!(
        deck.facts().time_stamp.as_deref(),
        Some("1970-01-03 02:33:54 +0100")
    );
}

fn reference(id: u64) -> ProtoWriter {
    let mut r = ProtoWriter::new();
    r.varint(1, id);
    r
}

#[test]
fn keynote_6_names_its_language_locale_and_build_history() {
    let mut w = IwaWriter::new();
    let mut add = |id: u64, type_id: u32, payload: &ProtoWriter| {
        w.object(&ArchiveSpec {
            identifier: id,
            messages: vec![(type_id, payload.finish())],
            references: vec![],
        });
    };
    let mut locale = ProtoWriter::new();
    locale.string(4, "en_FR").string(9, "fr_FR").varint(10, 1);
    let mut settings = ProtoWriter::new();
    settings.message(1, &locale).string(3, "en-GB");
    add(
        1,
        1,
        ProtoWriter::new().message(2, &reference(2)).message(3, &settings),
    );
    add(2, 2, ProtoWriter::new().message(3, &ProtoWriter::new()));
    let bytes = zip_package(
        &[
            ("Index/Document.iwa", &w.finish()),
            ("Metadata/BuildVersionHistory.plist", HISTORY),
        ],
        false,
    );
    assert_eq!(
        open_bytes(bytes).unwrap().facts(),
        &DocumentFacts {
            build_history: vec!["local build-Oct 16 2012".into(), "M9.0-6194-2".into()],
            language: Some("en-GB".into()),
            locale: Some("en_FR".into()),
            ..DocumentFacts::default()
        }
    );
}

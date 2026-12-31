//! Show settings (ADR 0044): presentation type, loop, self-playing delays, restart when idle.

use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};
use keynote::{open_bytes, ShowKind, ShowSettings};

fn apxl(attributes: &str) -> ShowSettings {
    let xml = format!(
        r#"<key:presentation xmlns:key="k" xmlns:sfa="a" key:version="92008102400" {attributes}><key:slide-list/></key:presentation>"#
    );
    open_bytes(zip_package(&[("index.apxl", xml.as_bytes())], false))
        .unwrap()
        .show()
        .clone()
}

#[test]
fn keynote_2_5_keeps_the_show_settings_on_the_presentation() {
    let show = apxl(
        r#"key:play-mode="interactive" key:kiosk-slide-delay="5" key:kiosk-build-delay="2.5" key:mode="once" key:idle-timer-active="false""#,
    );
    assert_eq!(
        show,
        ShowSettings {
            kind: Some(ShowKind::Normal),
            looping: Some(false),
            slide_delay: Some(5.0),
            build_delay: Some(2.5),
            idle_restart: Some(false),
            ..ShowSettings::default()
        }
    );
}

#[test]
fn values_no_deck_shows_are_kept_as_stored_not_guessed() {
    let show = apxl(r#"key:play-mode="kiosk" key:mode="loop" key:idle-timer-active="maybe""#);
    assert_eq!(show.kind, None);
    assert_eq!(show.looping, None);
    assert_eq!(show.idle_restart, None);
    let unread: Vec<(&str, &str)> = show
        .unread
        .iter()
        .map(|(n, v)| (n.as_str(), v.as_str()))
        .collect();
    assert_eq!(
        unread,
        vec![
            ("key:play-mode", "kiosk"),
            ("key:mode", "loop"),
            ("key:idle-timer-active", "maybe")
        ]
    );
}

#[test]
fn a_deck_without_settings_has_none() {
    assert!(apxl("").is_empty());
}

fn reference(id: u64) -> ProtoWriter {
    let mut r = ProtoWriter::new();
    r.varint(1, id);
    r
}

fn iwa(show: &mut ProtoWriter) -> ShowSettings {
    let mut w = IwaWriter::new();
    let mut add = |id: u64, type_id: u32, payload: &ProtoWriter| {
        w.object(&ArchiveSpec {
            identifier: id,
            messages: vec![(type_id, payload.finish())],
            references: vec![],
        });
    };
    add(1, 1, ProtoWriter::new().message(2, &reference(2)));
    add(2, 2, show.message(3, &ProtoWriter::new()));
    open_bytes(zip_package(&[("Index/Document.iwa", &w.finish())], false))
        .unwrap()
        .show()
        .clone()
}

#[test]
fn keynote_6_keeps_the_delays_and_the_idle_time_on_the_show() {
    let mut show = ProtoWriter::new();
    show.varint(8, 0)
        .varint(9, 0)
        .fixed64(10, 7.5f64.to_bits())
        .fixed64(11, 1.5f64.to_bits())
        .varint(15, 0)
        .fixed64(16, 600f64.to_bits())
        .varint(18, 0);
    assert_eq!(
        iwa(&mut show),
        ShowSettings {
            slide_delay: Some(7.5),
            build_delay: Some(1.5),
            idle_delay: Some(600.0),
            ..ShowSettings::default()
        }
    );
}

#[test]
fn a_set_keynote_6_flag_of_unknown_meaning_is_listed() {
    let mut show = ProtoWriter::new();
    show.varint(8, 0).varint(9, 1).varint(18, 2);
    let unread: Vec<(String, String)> = iwa(&mut show).unread;
    assert_eq!(
        unread,
        vec![
            ("show field 9".to_owned(), "1".to_owned()),
            ("show field 18".to_owned(), "2".to_owned())
        ]
    );
}

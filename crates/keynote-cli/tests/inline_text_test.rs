//! `kn text` with pictures inside a line of text (ADR 0050): a text box holding only a
//! picture adds no empty block to the plain text, and `--styles` names the picture's file.

use std::process::Command;

use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};

fn reference(id: u64) -> ProtoWriter {
    let mut r = ProtoWriter::new();
    r.varint(1, id);
    r
}

/// One slide, three text boxes: `one`, a picture alone (`<pic>`), `two`.
fn deck() -> Vec<u8> {
    let mut w = IwaWriter::new();
    let mut add = |id: u64, type_id: u32, payload: &ProtoWriter| {
        w.object(&ArchiveSpec {
            identifier: id,
            messages: vec![(type_id, payload.finish())],
            references: vec![],
        });
    };
    add(1, 1, ProtoWriter::new().message(2, &reference(2)));
    let tree = ProtoWriter::new().message(2, &reference(3)).clone();
    add(2, 2, ProtoWriter::new().message(3, &tree));
    add(3, 4, ProtoWriter::new().message(2, &reference(10)));
    let mut slide = ProtoWriter::new();
    for (shape, storage, text) in [(20, 21, "one"), (22, 23, "\u{fffc}"), (24, 25, "two")] {
        slide.message(7, &reference(shape));
        add(shape, 2011, ProtoWriter::new().message(2, &reference(storage)));
        let mut storage_message = ProtoWriter::new();
        storage_message.string(3, text);
        if storage == 23 {
            let mut entry = ProtoWriter::new();
            entry.varint(1, 0).message(2, &reference(30));
            storage_message.message(9, ProtoWriter::new().message(1, &entry));
        }
        add(storage, 2001, &storage_message);
    }
    add(10, 5, &slide);
    add(30, 2003, ProtoWriter::new().message(1, &reference(40)));
    let mut size = ProtoWriter::new();
    size.fixed32(1, 20f32.to_bits()).fixed32(2, 10f32.to_bits());
    let mut geometry = ProtoWriter::new();
    geometry.message(2, &size);
    let mut picture = ProtoWriter::new();
    picture
        .message(1, ProtoWriter::new().message(1, &geometry))
        .message(11, &reference(129));
    add(40, 3005, &picture);
    let mut data = ProtoWriter::new();
    data.varint(1, 129)
        .string(3, "logo.png")
        .string(4, "logo-129.png");
    add(90, 11006, ProtoWriter::new().message(4, &data));
    let files = [
        ("Index/Document.iwa", w.finish()),
        ("Data/logo-129.png", b"png".to_vec()),
    ];
    let files: Vec<(&str, &[u8])> = files.iter().map(|(n, d)| (*n, d.as_slice())).collect();
    zip_package(&files, false)
}

fn kn_text(flags: &[&str]) -> String {
    // One folder per call: the tests of this file run at the same time.
    let name = format!("kn-inline-text-{}-{}", std::process::id(), flags.len());
    let dir = std::env::temp_dir().join(name);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("inline.key");
    std::fs::write(&path, deck()).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_kn"))
        .arg("text")
        .args(flags)
        .arg(&path)
        .output()
        .unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(output.status.success(), "{output:?}");
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn a_box_holding_only_a_picture_adds_no_empty_block() {
    assert_eq!(kn_text(&[]), "--- slide 1 ---\none\n\ntwo\n");
}

#[test]
fn styles_name_the_picture_in_the_line() {
    let out = kn_text(&["--styles"]);
    assert!(out.contains("{picture logo-129.png}"), "{out}");
}

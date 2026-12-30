use std::process::Command;

use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};

fn kn(args: &[&str]) -> (i32, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_kn"))
        .args(args)
        .output()
        .expect("kn runs");
    (
        output.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&output.stdout).into_owned(),
    )
}

fn deck() -> std::path::PathBuf {
    let mut writer = IwaWriter::new();
    let text = ProtoWriter::new().string(3, "Hello").finish();
    writer.object(&ArchiveSpec {
        identifier: 1,
        messages: vec![(1, vec![])],
        references: vec![9],
    });
    writer.object(&ArchiveSpec {
        identifier: 9,
        messages: vec![(2001, text)],
        references: vec![],
    });
    let path = std::env::temp_dir().join(format!("kn-cli-{}.key", std::process::id()));
    std::fs::write(
        &path,
        zip_package(&[("Index/Document.iwa", &writer.finish())], false),
    )
    .unwrap();
    path
}

#[test]
fn help_version_and_usage_errors() {
    assert_eq!(kn(&["--help"]).0, 0);
    assert!(kn(&["help", "dump"]).1.contains("--fields"));
    assert!(kn(&["--version"]).1.starts_with("kn "));
    assert_eq!(kn(&["frobnicate"]).0, 2);
    assert_eq!(kn(&["info"]).0, 2);
    assert_eq!(kn(&["info", "/no/such/file.key"]).0, 1);
}

#[test]
fn text_prints_slides_and_notes() {
    let xml = b"<key:presentation><key:slide-list><key:slide><key:bullets><key:headline><key:text>\
        <sf:text-storage><sf:text-body><sf:p>Hello</sf:p></sf:text-body></sf:text-storage></key:text>\
        </key:headline></key:bullets><key:notes><sf:text-storage><sf:text-body><sf:p>Psst</sf:p>\
        </sf:text-body></sf:text-storage></key:notes></key:slide></key:slide-list></key:presentation>";
    let path = std::env::temp_dir().join(format!("kn-text-{}.key", std::process::id()));
    std::fs::write(&path, zip_package(&[("index.apxl", xml)], false)).unwrap();
    let (code, text) = kn(&["text", "--notes", path.to_str().unwrap()]);
    assert_eq!(code, 0);
    assert_eq!(text, "--- slide 1 ---\nHello\nnotes:\nPsst\n");
    assert_eq!(kn(&["text", "--bogus", "x"]).0, 2);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn table_prints_tab_separated_rows() {
    let xml =
        br#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a"><key:slide-list><key:slide><key:page>
        <sf:layers><sf:layer><sf:drawables><sf:tabular-info><sf:tabular-model>
        <sf:grid sf:numrows="1" sf:numcols="2"><sf:datasource><sf:n sf:v="2" sf:ct="0"/>
        <sf:t><sf:ct sfa:s="x"/></sf:t></sf:datasource></sf:grid></sf:tabular-model></sf:tabular-info>
        </sf:drawables></sf:layer></sf:layers></key:page></key:slide></key:slide-list></key:presentation>"#;
    let path = std::env::temp_dir().join(format!("kn-table-{}.key", std::process::id()));
    std::fs::write(&path, zip_package(&[("index.apxl", xml)], false)).unwrap();
    let (code, text) = kn(&["table", path.to_str().unwrap()]);
    assert_eq!(code, 0);
    assert_eq!(text, "--- slide 1 table 1 (1 x 2) ---\n2\tx\n");
    std::fs::remove_file(path).unwrap();
}

#[test]
fn info_and_dump_read_an_iwa_deck() {
    let path = deck();
    let file = path.to_str().unwrap();
    let (code, info) = kn(&["info", file]);
    assert_eq!(code, 0);
    assert!(
        info.contains("generation: iwa") && info.contains("objects: 2"),
        "{info}"
    );
    assert!(info.contains("slides: 0"), "no show object, so no slides: {info}");
    assert!(info.contains("masters: 0"), "{info}");
    let (code, dump) = kn(&["dump", "--type", "2001", "--fields", file]);
    assert_eq!(code, 0);
    assert!(
        dump.contains("#9 type 2001") && dump.contains("3: \"Hello\""),
        "{dump}"
    );
    assert!(!dump.contains("#1 "), "filtered by type");
    std::fs::remove_file(path).unwrap();
}

#[test]
fn help_pages_start_with_their_title() {
    for command in ["info", "text", "table", "dump"] {
        let (code, text) = kn(&["help", command]);
        assert_eq!(code, 0);
        assert!(text.starts_with(&format!("kn {command} - ")), "{command}: {text}");
    }
}

#[test]
fn serve_on_port_zero_prints_the_bound_port() {
    use std::io::{BufRead, BufReader};
    let dir = std::env::temp_dir().join(format!("kn-serve-port-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_kn"))
        .args(["serve", "--addr", "127.0.0.1:0"])
        .arg(&dir)
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let mut line = String::new();
    BufReader::new(child.stdout.take().unwrap())
        .read_line(&mut line)
        .unwrap();
    let _ = child.kill();
    let _ = child.wait();
    std::fs::remove_dir_all(&dir).unwrap();
    let port: u16 = line
        .trim()
        .trim_end_matches('/')
        .rsplit(':')
        .next()
        .unwrap()
        .parse()
        .unwrap();
    assert!(
        line.starts_with("serving 0 decks on http://127.0.0.1:") && port != 0,
        "{line}"
    );
}

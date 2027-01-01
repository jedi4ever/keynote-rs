//! `kn pdf`: the deck as a PDF, one slide per page, printed by a browser the user has. The
//! tests stand a small script in for the browser.
#![cfg(unix)]

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use iwork_testkit::zip_package;

const XML: &[u8] = br#"<key:presentation xmlns:key="k" xmlns:sf="s"><key:slide-list>
  <key:slide><key:page><sf:layers><sf:layer><sf:drawables><sf:shape><sf:text><sf:text-storage>
    <sf:text-body><sf:p>first box</sf:p></sf:text-body></sf:text-storage></sf:text></sf:shape>
    </sf:drawables></sf:layer></sf:layers></key:page></key:slide>
  <key:slide><key:page><sf:layers><sf:layer><sf:drawables><sf:shape><sf:text><sf:text-storage>
    <sf:text-body><sf:p>second box</sf:p></sf:text-body></sf:text-storage></sf:text></sf:shape>
    </sf:drawables></sf:layer></sf:layers></key:page></key:slide>
  </key:slide-list></key:presentation>"#;

/// Stands in for the browser: writes a file where `--print-to-pdf=` says, keeps the page it
/// was asked to print and logs its arguments.
const BROWSER: &str = "#!/bin/sh\nfor a in \"$@\"; do case \"$a\" in \
--print-to-pdf=*) printf '%%PDF-1.4 stand-in' > \"${a#--print-to-pdf=}\";; \
file://*) cp \"${a#file://}\" \"$KN_TEST_LOG/printed.html\";; esac; done\n\
echo \"$@\" > \"$KN_TEST_LOG/browser.log\"\n";

/// A folder with a two-slide deck and the stand-in browser.
fn scene(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("kn-pdf-test-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let entries: [(&str, &[u8]); 1] = [("index.apxl", XML)];
    std::fs::write(dir.join("talk.key"), zip_package(&entries, false)).unwrap();
    std::fs::write(dir.join("browser"), BROWSER).unwrap();
    std::fs::set_permissions(dir.join("browser"), std::fs::Permissions::from_mode(0o755)).unwrap();
    dir
}

fn kn(dir: &Path, browser: &str, args: &[&str]) -> (i32, String, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_kn"))
        .args(args)
        .env("KN_CHROME", dir.join(browser))
        .env("KN_TEST_LOG", dir)
        .output()
        .unwrap();
    (
        output.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

#[test]
fn the_browser_prints_the_print_page_of_every_slide_to_the_pdf() {
    let dir = scene("all");
    let deck = dir.join("talk.key");
    let (code, stdout, err) = kn(&dir, "browser", &["pdf", deck.to_str().unwrap()]);
    assert_eq!(code, 0, "{err}");
    let out = dir.join("talk.pdf");
    assert_eq!(stdout, format!("{}: 2 pages\n", out.display()));
    assert!(std::fs::read(&out).unwrap().starts_with(b"%PDF"));
    // The page printed is the print page: one frame per slide, and no page header or footer.
    let printed = std::fs::read_to_string(dir.join("printed.html")).unwrap();
    assert_eq!(printed.matches("class=\"frame").count(), 2, "two slides");
    assert!(printed.contains("first box") && printed.contains("@page{size:"));
    let log = std::fs::read_to_string(dir.join("browser.log")).unwrap();
    assert!(
        log.contains("--no-pdf-header-footer") && log.contains("--headless"),
        "{log}"
    );
}

#[test]
fn only_the_listed_slides_into_the_named_file() {
    let dir = scene("list");
    let (deck, out) = (dir.join("talk.key"), dir.join("part.pdf"));
    let args = [
        "pdf",
        "--slides",
        "2",
        "-o",
        out.to_str().unwrap(),
        deck.to_str().unwrap(),
    ];
    let (code, stdout, err) = kn(&dir, "browser", &args);
    assert_eq!(code, 0, "{err}");
    assert_eq!(stdout, format!("{}: 1 pages\n", out.display()));
    let printed = std::fs::read_to_string(dir.join("printed.html")).unwrap();
    assert!(
        printed.contains("second box") && !printed.contains("first box"),
        "slide 2 only"
    );
}

#[test]
fn without_a_browser_it_says_what_it_needs_and_writes_nothing() {
    let dir = scene("missing");
    let deck = dir.join("talk.key");
    let (code, _, err) = kn(&dir, "no-browser", &["pdf", deck.to_str().unwrap()]);
    assert_eq!(code, 1);
    assert!(err.contains("Chrome") && err.contains("KN_CHROME"), "{err}");
    assert!(!dir.join("talk.pdf").exists());
    let (code, _, _) = kn(&dir, "browser", &["pdf", "--slides", "9", deck.to_str().unwrap()]);
    assert_eq!(code, 2, "a slide that does not exist is a usage error");
}

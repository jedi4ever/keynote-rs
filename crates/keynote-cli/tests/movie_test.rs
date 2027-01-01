//! `kn movie`: a slideshow movie with a chapter per slide, made by a browser (one picture
//! per slide) and `ffmpeg` (the movie). The tests stand two small scripts in for them.
#![cfg(unix)]

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use iwork_testkit::zip_package;

const XML: &[u8] = br#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a"><key:slide-list>
  <key:slide><key:title-placeholder sfa:ID="T1"><key:text><sf:text-storage><sf:text-body>
    <sf:p>Fish = chips; more</sf:p></sf:text-body></sf:text-storage></key:text></key:title-placeholder>
    <key:page><sf:layers><sf:layer><sf:drawables><sf:title-placeholder-ref sfa:IDREF="T1"/>
    </sf:drawables></sf:layer></sf:layers></key:page></key:slide>
  <key:slide><key:page><sf:layers><sf:layer><sf:drawables><sf:shape><sf:text><sf:text-storage>
    <sf:text-body><sf:p>a box</sf:p></sf:text-body></sf:text-storage></sf:text></sf:shape>
    </sf:drawables></sf:layer></sf:layers></key:page></key:slide>
  </key:slide-list></key:presentation>"#;

/// Stands in for the browser: writes a file where `--screenshot=` says, logs its arguments.
const BROWSER: &str = "#!/bin/sh\nfor a in \"$@\"; do case \"$a\" in --screenshot=*) \
printf PNG > \"${a#--screenshot=}\";; esac; done\necho \"$@\" >> \"$KN_TEST_LOG/browser.log\"\n";

/// Stands in for ffmpeg: keeps every input file it is given, writes the last argument.
const FFMPEG: &str = "#!/bin/sh\necho \"$@\" > \"$KN_TEST_LOG/ffmpeg.log\"\nprev=\nfor a in \"$@\"; do \
[ \"$prev\" = -i ] && cp \"$a\" \"$KN_TEST_LOG/\"; prev=$a; last=$a; done\nprintf MOV > \"$last\"\n";

/// A folder with a two-slide deck (slide 1 titled, slide 2 not) and the two stand-ins.
fn scene(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("kn-movie-test-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let entries: [(&str, &[u8]); 1] = [("index.apxl", XML)];
    std::fs::write(dir.join("talk.key"), zip_package(&entries, false)).unwrap();
    for (file, script) in [("browser", BROWSER), ("ffmpeg", FFMPEG)] {
        std::fs::write(dir.join(file), script).unwrap();
        std::fs::set_permissions(dir.join(file), std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    dir
}

fn kn(dir: &Path, browser: &str, ffmpeg: &str, args: &[&str]) -> (i32, String, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_kn"))
        .args(args)
        .env("KN_CHROME", dir.join(browser))
        .env("KN_FFMPEG", dir.join(ffmpeg))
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
fn every_slide_is_a_picture_for_its_seconds_and_a_chapter_with_its_title() {
    let dir = scene("chapters");
    let (deck, out) = (dir.join("talk.key"), dir.join("talk.mov"));
    let args = [
        "movie",
        "--seconds",
        "2",
        "-o",
        out.to_str().unwrap(),
        deck.to_str().unwrap(),
    ];
    let (code, stdout, err) = kn(&dir, "browser", "ffmpeg", &args);
    assert_eq!(code, 0, "{err}");
    assert_eq!(
        stdout,
        format!("{}: 2 slides, 4 seconds, 2 chapters\n", out.display())
    );
    assert_eq!(std::fs::read(&out).unwrap(), b"MOV");

    // One browser run per slide, at the slide's size (1024 x 768 when the deck has none).
    let browser = std::fs::read_to_string(dir.join("browser.log")).unwrap();
    assert_eq!(browser.lines().count(), 2, "{browser}");
    assert!(
        browser.lines().all(|l| l.contains("--window-size=1024,768")),
        "{browser}"
    );

    // The pictures in order, each for 2 seconds (the last named twice, as ffmpeg wants).
    let list = std::fs::read_to_string(dir.join("slides.txt")).unwrap();
    let want = "file '1.png'\nduration 2\nfile '2.png'\nduration 2\nfile '2.png'\n";
    assert_eq!(list, want);

    // A chapter per slide: its title (ffmpeg's special characters escaped), else its number.
    let chapters = std::fs::read_to_string(dir.join("chapters.txt")).unwrap();
    let want = ";FFMETADATA1\n\
[CHAPTER]\nTIMEBASE=1/1000\nSTART=0\nEND=2000\ntitle=Fish \\= chips\\; more\n\
[CHAPTER]\nTIMEBASE=1/1000\nSTART=2000\nEND=4000\ntitle=Slide 2\n";
    assert_eq!(chapters, want);
    let ffmpeg = std::fs::read_to_string(dir.join("ffmpeg.log")).unwrap();
    assert!(
        ffmpeg.contains("-map_chapters 1") && ffmpeg.contains("yuv420p"),
        "{ffmpeg}"
    );
}

#[test]
fn only_the_listed_slides_and_a_default_name_beside_the_deck() {
    let dir = scene("list");
    let deck = dir.join("talk.key");
    let (code, stdout, err) = kn(
        &dir,
        "browser",
        "ffmpeg",
        &["movie", "--slides", "2", deck.to_str().unwrap()],
    );
    assert_eq!(code, 0, "{err}");
    let out = dir.join("talk.mov");
    assert_eq!(
        stdout,
        format!("{}: 1 slides, 5 seconds, 1 chapters\n", out.display())
    );
    let chapters = std::fs::read_to_string(dir.join("chapters.txt")).unwrap();
    assert!(
        chapters.ends_with("START=0\nEND=5000\ntitle=Slide 2\n"),
        "{chapters}"
    );
}

#[test]
fn a_missing_helper_is_named_with_how_to_point_at_it() {
    let dir = scene("missing");
    let deck = dir.join("talk.key");
    let (code, _, err) = kn(&dir, "no-browser", "ffmpeg", &["movie", deck.to_str().unwrap()]);
    assert_eq!(code, 1);
    assert!(err.contains("Chrome") && err.contains("KN_CHROME"), "{err}");
    let (code, _, err) = kn(&dir, "browser", "no-ffmpeg", &["movie", deck.to_str().unwrap()]);
    assert_eq!(code, 1);
    assert!(err.contains("ffmpeg") && err.contains("KN_FFMPEG"), "{err}");
    assert!(!dir.join("talk.mov").exists(), "nothing is written without both");
}

#[test]
fn seconds_must_be_a_positive_number() {
    let dir = scene("usage");
    let deck = dir.join("talk.key");
    for bad in ["0", "-1", "soon"] {
        let (code, _, err) = kn(
            &dir,
            "browser",
            "ffmpeg",
            &["movie", "--seconds", bad, deck.to_str().unwrap()],
        );
        assert_eq!(code, 2, "{bad}: {err}");
    }
}

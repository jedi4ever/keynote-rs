//! End to end: the real `kn` binary and the real `install.sh` against a fake release in a
//! temporary folder (file:// URLs, no network). Needs `sh`, `curl`, `tar` and
//! `sha256sum`/`shasum`, as on the release machines.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::{Mutex, MutexGuard};

const KN: &str = env!("CARGO_BIN_EXE_kn");

/// The repository root, read at run time: a compile-time path would point at the temporary
/// worktree the pre-push hook built in (it shares `target/`).
fn root() -> PathBuf {
    PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("run through cargo")).join("../..")
}

/// One test at a time: a test that writes an executable while another test starts a process
/// makes that child inherit the open file, and running the copy then fails with "Text file
/// busy" (ETXTBSY).
static SERIAL: Mutex<()> = Mutex::new(());

fn serial() -> MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// A fresh temporary folder, removed when the test ends.
struct Temp(PathBuf);

impl Temp {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("kn-e2e-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn run(cmd: &mut Command) -> Output {
    cmd.output().expect("command runs")
}

fn text(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

/// The archive name this build installs, from `kn version` (`kn X (TARGET)`).
fn target() -> String {
    let out = text(&run(Command::new(KN).arg("version")));
    out.split('(')
        .nth(1)
        .and_then(|t| t.split(')').next())
        .unwrap()
        .to_owned()
}

/// A release folder holding `kn-<target>.tar.gz` (a stand-in `kn` printing `kn VERSION`)
/// and SHA256SUMS, as the release workflow publishes it.
fn fake_release(dir: &Path, version: &str) -> PathBuf {
    let release = dir.join("release");
    let name = format!("kn-{}", target());
    let stage = dir.join("stage").join(&name);
    fs::create_dir_all(&stage).unwrap();
    fs::create_dir_all(&release).unwrap();
    fs::write(stage.join("kn"), format!("#!/bin/sh\necho 'kn {version}'\n")).unwrap();
    assert!(run(Command::new("chmod").args(["755"]).arg(stage.join("kn")))
        .status
        .success());
    let archive = format!("{name}.tar.gz");
    let tar = run(Command::new("tar")
        .arg("-czf")
        .arg(release.join(&archive))
        .arg("-C")
        .arg(dir.join("stage"))
        .arg(&name));
    assert!(tar.status.success(), "{}", text(&tar));
    let sums = run(Command::new("sh")
        .arg("-c")
        .arg("sha256sum -- *.tar.gz 2>/dev/null || shasum -a 256 -- *.tar.gz")
        .current_dir(&release));
    fs::write(release.join("SHA256SUMS"), &sums.stdout).unwrap();
    release
}

fn url(path: &Path) -> String {
    format!("file://{}", path.display())
}

/// A copy of the real `kn` in DIR/bin, as an installed one.
fn installed_kn(dir: &Path) -> PathBuf {
    let bin = dir.join("bin");
    fs::create_dir_all(&bin).unwrap();
    fs::copy(KN, bin.join("kn")).unwrap();
    bin.join("kn")
}

fn update(kn: &Path, release: &Path, args: &[&str]) -> Output {
    run(Command::new(kn)
        .arg("update")
        .args(args)
        .env("KN_BASE_URL", url(release))
        .env("KN_INSTALL_SCRIPT_URL", url(&root().join("install.sh"))))
}

#[test]
fn install_sh_installs_a_release_into_an_empty_folder() {
    let _serial = serial();
    let temp = Temp::new("install");
    let release = fake_release(&temp.0, "9.9.9");
    let dir = temp.0.join("fresh/bin");
    let out = run(Command::new("sh")
        .arg(root().join("install.sh"))
        .env("KN_BASE_URL", url(&release))
        .env("KN_INSTALL_DIR", &dir));
    assert!(out.status.success(), "{}", text(&out));
    assert!(text(&out).contains("installed kn 9.9.9"), "{}", text(&out));
    assert_eq!(text(&run(&mut Command::new(dir.join("kn")))), "kn 9.9.9\n");
}

#[test]
fn kn_update_replaces_the_running_binary_with_the_release() {
    let _serial = serial();
    let temp = Temp::new("update");
    let release = fake_release(&temp.0, "9.9.9");
    let kn = installed_kn(&temp.0);
    let out = update(&kn, &release, &["--version", "v9.9.9"]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(text(&out).contains("-> v9.9.9"), "{}", text(&out));
    assert_eq!(text(&run(&mut Command::new(&kn))), "kn 9.9.9\n");
}

#[test]
fn a_download_that_does_not_match_its_checksum_changes_nothing() {
    let _serial = serial();
    let temp = Temp::new("tampered");
    let release = fake_release(&temp.0, "9.9.9");
    let sums = fs::read_to_string(release.join("SHA256SUMS")).unwrap();
    // Change the first hex digit to a different one (a fixed digit could equal the real one).
    let first = if sums.starts_with('0') { '1' } else { '0' };
    fs::write(release.join("SHA256SUMS"), format!("{first}{}", &sums[1..])).unwrap();
    let kn = installed_kn(&temp.0);
    let before = fs::read(&kn).unwrap();
    let out = update(&kn, &release, &["--version", "v9.9.9"]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert!(text(&out).contains("checksum mismatch"), "{}", text(&out));
    assert_eq!(
        fs::read(&kn).unwrap(),
        before,
        "the installed kn must be unchanged"
    );
}

#[test]
fn a_missing_release_fails_without_touching_the_binary() {
    let _serial = serial();
    let temp = Temp::new("missing");
    let kn = installed_kn(&temp.0);
    let before = fs::read(&kn).unwrap();
    let out = update(&kn, &temp.0.join("nowhere"), &["--version", "v9.9.9"]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert_eq!(fs::read(&kn).unwrap(), before);
}

#[test]
fn version_and_update_report_usage_errors_with_exit_code_2() {
    let _serial = serial();
    let out = run(Command::new(KN).args(["version"]));
    assert!(out.status.success());
    assert!(text(&out).starts_with(&format!("kn {} (", env!("CARGO_PKG_VERSION"))));
    for args in [
        &["version", "--bogus"][..],
        &["update", "--bogus"],
        &["update", "--version"],
    ] {
        let out = run(Command::new(KN).args(args));
        assert_eq!(out.status.code(), Some(2), "{args:?}: {}", text(&out));
    }
    let help = run(Command::new(KN).args(["help", "update"]));
    assert!(text(&help).contains("SHA256SUMS"));
}

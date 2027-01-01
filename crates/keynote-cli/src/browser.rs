//! The browser `kn movie` and `kn pdf` draw slides with: a Chrome or Chromium the user has
//! installed, run headless on a page in a scratch folder. It is not part of `kn` nor
//! shipped with it.

use std::path::{Path, PathBuf};
use std::process::Command;

const NAMES: [&str; 5] = [
    "google-chrome",
    "google-chrome-stable",
    "chromium",
    "chromium-browser",
    "chrome",
];
const MAC: [&str; 2] = [
    "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
    "/Applications/Chromium.app/Contents/MacOS/Chromium",
];

/// `name` on the `PATH`.
fn on_path(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|dir| dir.join(name))
        .find(|p| p.is_file())
}

/// The program `variable` names when set (it must exist), else the first of `names` found.
pub(crate) fn program(variable: &str, names: &[&str], fixed: &[&str]) -> Option<PathBuf> {
    if let Some(set) = std::env::var_os(variable).filter(|v| !v.is_empty()) {
        return Some(PathBuf::from(set)).filter(|p| p.is_file());
    }
    let found = names.iter().find_map(|name| on_path(name));
    found.or_else(|| fixed.iter().map(PathBuf::from).find(|p| p.is_file()))
}

/// The browser found on this machine.
pub(crate) struct Browser(PathBuf);

impl Browser {
    /// For `command` (`movie`, `pdf`), which `does` something with it (for the message).
    pub(crate) fn find(command: &str, does: &str) -> Result<Self, String> {
        program("KN_CHROME", &NAMES, &MAC).map(Self).ok_or_else(|| {
            format!(
                "`kn {command}` {does} with Chrome or Chromium and found neither: \
install one, or set KN_CHROME to the program"
            )
        })
    }

    /// Runs it headless on `work/PAGE` with `job` (what to write where); `made` is the file
    /// the job writes. An error says what the browser said when `made` is missing or empty.
    pub(crate) fn run(&self, work: &Path, page: &str, job: &[String], made: &Path) -> Result<(), String> {
        let profile = work.join("browser");
        let extra = std::env::var("KN_CHROME_ARGS").unwrap_or_default();
        let done = Command::new(&self.0)
            .args(["--headless=new", "--disable-gpu", "--hide-scrollbars"])
            .arg(format!("--user-data-dir={}", profile.display()))
            .args(job)
            .args(extra.split_whitespace())
            .arg(format!("file://{}", work.join(page).display()))
            // The browser's own temporary files go where they are removed with the rest.
            .env("TMPDIR", &profile)
            .output()
            .map_err(|e| format!("{}: {e}", self.0.display()))?;
        if made.metadata().is_ok_and(|m| m.len() > 0) {
            return Ok(());
        }
        let said = String::from_utf8_lossy(&done.stderr);
        let said = said.lines().last().unwrap_or("").trim();
        Err(format!(
            "{} wrote nothing for {page} ({said}); in a container it may need \
KN_CHROME_ARGS=--no-sandbox",
            self.0.display()
        ))
    }
}

/// A scratch folder (with a `browser` folder for the browser's own files), removed when
/// dropped.
pub(crate) struct WorkDir(PathBuf);

impl WorkDir {
    pub(crate) fn new(command: &str) -> std::io::Result<Self> {
        let dir = std::env::temp_dir().join(format!("kn-{command}-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("browser"))?;
        Ok(Self(dir.canonicalize()?))
    }

    pub(crate) fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for WorkDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

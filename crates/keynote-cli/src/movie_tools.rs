//! What `kn movie` hands to the two programs it needs (a Chrome or Chromium, `ffmpeg`),
//! and how it finds and runs them. Neither is part of `kn` nor shipped with it.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Added to the one-slide print page: the slide fills the window, nothing around it.
pub(crate) const FILL_WINDOW: &str =
    "<style>html,body{overflow:hidden}.deck{margin:0!important}.frame{margin:0!important;outline:0!important}</style>";

/// Frames per second of the movie (stills: the rate only sets how finely it can be cut).
const RATE: u32 = 30;

const BROWSERS: [&str; 5] = [
    "google-chrome",
    "google-chrome-stable",
    "chromium",
    "chromium-browser",
    "chrome",
];
const MAC_BROWSERS: [&str; 2] = [
    "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
    "/Applications/Chromium.app/Contents/MacOS/Chromium",
];

/// The two helper programs.
pub(crate) struct Tools {
    browser: PathBuf,
    ffmpeg: PathBuf,
}

/// `name` on the `PATH`.
fn on_path(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|dir| dir.join(name))
        .find(|p| p.is_file())
}

/// The program `variable` names when set (it must exist), else the first of `names` found.
fn program(variable: &str, names: &[&str], fixed: &[&str]) -> Option<PathBuf> {
    if let Some(set) = std::env::var_os(variable).filter(|v| !v.is_empty()) {
        return Some(PathBuf::from(set)).filter(|p| p.is_file());
    }
    let found = names.iter().find_map(|name| on_path(name));
    found.or_else(|| fixed.iter().map(PathBuf::from).find(|p| p.is_file()))
}

impl Tools {
    pub(crate) fn find() -> Result<Self, String> {
        let browser = program("KN_CHROME", &BROWSERS, &MAC_BROWSERS).ok_or(
            "`kn movie` draws the slides with Chrome or Chromium and found neither: \
install one, or set KN_CHROME to the program",
        )?;
        let ffmpeg = program("KN_FFMPEG", &["ffmpeg"], &[]).ok_or(
            "`kn movie` writes the movie with ffmpeg and did not find it: \
install it, or set KN_FFMPEG to the program",
        )?;
        Ok(Self { browser, ffmpeg })
    }

    /// Draws `work/NUMBER.html` into `work/NUMBER.png` at `pixels` (width, height).
    pub(crate) fn draw(&self, work: &Path, number: usize, pixels: (u32, u32)) -> Result<(), String> {
        let picture = work.join(format!("{number}.png"));
        let profile = work.join("browser");
        let extra = std::env::var("KN_CHROME_ARGS").unwrap_or_default();
        let done = Command::new(&self.browser)
            .args(["--headless=new", "--disable-gpu", "--hide-scrollbars"])
            .args(["--force-device-scale-factor=1", "--virtual-time-budget=5000"])
            .arg(format!("--window-size={},{}", pixels.0, pixels.1))
            .arg(format!("--user-data-dir={}", profile.display()))
            .arg(format!("--screenshot={}", picture.display()))
            .args(extra.split_whitespace())
            .arg(format!(
                "file://{}",
                work.join(format!("{number}.html")).display()
            ))
            // The browser's own temporary files go where they are removed with the rest.
            .env("TMPDIR", &profile)
            .output()
            .map_err(|e| format!("{}: {e}", self.browser.display()))?;
        if picture.metadata().is_ok_and(|m| m.len() > 0) {
            return Ok(());
        }
        let said = String::from_utf8_lossy(&done.stderr);
        let said = said.lines().last().unwrap_or("").trim();
        Err(format!(
            "{} drew no picture of slide {number} ({said}); in a container it may need \
KN_CHROME_ARGS=--no-sandbox",
            self.browser.display()
        ))
    }

    /// Writes the movie `output` from `work/slides.txt` and `work/chapters.txt`.
    pub(crate) fn encode(&self, work: &Path, output: &Path, width: Option<u32>) -> Result<(), String> {
        // H.264 wants even sizes; `-2` keeps the shape at an even height.
        let scale = width.map_or_else(
            || "scale=trunc(iw/2)*2:trunc(ih/2)*2".to_owned(),
            |w| format!("scale={}:-2", w - w % 2),
        );
        let filter = format!("fps={RATE},{scale},format=yuv420p");
        let done = Command::new(&self.ffmpeg)
            .current_dir(work)
            .args([
                "-y",
                "-v",
                "error",
                "-f",
                "concat",
                "-safe",
                "0",
                "-i",
                "slides.txt",
            ])
            .args([
                "-i",
                "chapters.txt",
                "-map",
                "0:v",
                "-map_metadata",
                "1",
                "-map_chapters",
                "1",
            ])
            .args(["-vf", &filter, "-c:v", "libx264", "-movflags", "+faststart"])
            .arg(output)
            .output()
            .map_err(|e| format!("{}: {e}", self.ffmpeg.display()))?;
        if done.status.success() && output.is_file() {
            return Ok(());
        }
        let said = String::from_utf8_lossy(&done.stderr);
        Err(format!("ffmpeg wrote no movie: {}", said.trim()))
    }
}

/// A scratch folder, removed when dropped.
pub(crate) struct WorkDir(PathBuf);

impl WorkDir {
    pub(crate) fn new() -> std::io::Result<Self> {
        let dir = std::env::temp_dir().join(format!("kn-movie-{}", std::process::id()));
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

/// A number of seconds without a needless fraction: `5`, `2.5`.
pub(crate) fn plain(seconds: f64) -> String {
    let text = format!("{seconds:.3}");
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

/// ffmpeg's list of pictures: each for `seconds`; the last is named twice, or its
/// duration is not kept.
pub(crate) fn slide_list(numbers: &[usize], seconds: f64) -> String {
    let mut list = String::new();
    for number in numbers {
        let _ = write!(list, "file '{number}.png'\nduration {}\n", plain(seconds));
    }
    if let Some(last) = numbers.last() {
        let _ = writeln!(list, "file '{last}.png'");
    }
    list
}

/// ffmpeg's metadata file: a chapter per slide, in milliseconds, titled `name`.
pub(crate) fn chapter_list(chapters: &[(usize, String)], seconds: f64) -> String {
    let mut list = String::from(";FFMETADATA1\n");
    let mut start = 0.0;
    for (_, name) in chapters {
        let end = start + seconds * 1000.0;
        let mut title = String::new();
        for c in name.chars() {
            // `=`, `;`, `#`, `\` and line ends are special in this file.
            match c {
                '=' | ';' | '#' | '\\' => title.extend(['\\', c]),
                '\n' | '\r' => title.push(' '),
                _ => title.push(c),
            }
        }
        let _ = write!(
            list,
            "[CHAPTER]\nTIMEBASE=1/1000\nSTART={start:.0}\nEND={end:.0}\ntitle={title}\n"
        );
        start = end;
    }
    list
}

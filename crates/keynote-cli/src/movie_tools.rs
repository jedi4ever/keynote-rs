//! What `kn movie` hands to the two programs it needs (a browser, see `browser.rs`, and
//! `ffmpeg`), and how it runs them. Neither is part of `kn` nor shipped with it.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::browser::{program, Browser};

/// Added to the one-slide print page: the slide fills the window, nothing around it.
pub(crate) const FILL_WINDOW: &str =
    "<style>html,body{overflow:hidden}.deck{margin:0!important}.frame{margin:0!important;outline:0!important}</style>";

/// Frames per second of the movie (stills: the rate only sets how finely it can be cut).
const RATE: u32 = 30;

/// The two helper programs.
pub(crate) struct Tools {
    browser: Browser,
    ffmpeg: PathBuf,
}

impl Tools {
    pub(crate) fn find() -> Result<Self, String> {
        let browser = Browser::find("movie", "draws the slides")?;
        let ffmpeg = program("KN_FFMPEG", &["ffmpeg"], &[]).ok_or(
            "`kn movie` writes the movie with ffmpeg and did not find it: \
install it, or set KN_FFMPEG to the program",
        )?;
        Ok(Self { browser, ffmpeg })
    }

    /// Draws `work/NUMBER.html` into `work/NUMBER.png` at `pixels` (width, height).
    pub(crate) fn draw(&self, work: &Path, number: usize, pixels: (u32, u32)) -> Result<(), String> {
        let picture = work.join(format!("{number}.png"));
        let job = [
            "--force-device-scale-factor=1".to_owned(),
            "--virtual-time-budget=5000".to_owned(),
            format!("--window-size={},{}", pixels.0, pixels.1),
            format!("--screenshot={}", picture.display()),
        ];
        self.browser.run(work, &format!("{number}.html"), &job, &picture)
    }

    /// Writes the movie `output` from `work/slides.txt` and `work/chapters.txt`.
    pub(crate) fn encode(&self, work: &Path, output: &Path, width: Option<u32>) -> Result<(), String> {
        // H.264 wants even sizes; `-2` keeps the shape at an even height.
        let scale = width.map_or_else(
            || "scale=trunc(iw/2)*2:trunc(ih/2)*2".to_owned(),
            |w| format!("scale={}:-2", w - w % 2),
        );
        let filter = format!("fps={RATE},{scale},format=yuv420p");
        let inputs = "-y -v error -f concat -safe 0 -i slides.txt -i chapters.txt";
        let maps = "-map 0:v -map_metadata 1 -map_chapters 1";
        let done = Command::new(&self.ffmpeg)
            .current_dir(work)
            .args(inputs.split(' '))
            .args(maps.split(' '))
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

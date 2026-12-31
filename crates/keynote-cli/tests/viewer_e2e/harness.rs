//! The processes a browser test needs: the real `kn serve` binary on a free port, a
//! chromedriver, and a headless Chrome session through it (ADR 0019).
//!
//! Without Chrome or chromedriver a test is skipped with a note on standard error, unless
//! `KN_E2E_REQUIRED` is set (`make e2e`), which turns the skip into a failure.

use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use thirtyfour::prelude::{ChromiumLikeCapabilities, DesiredCapabilities, WebDriver, WebDriverResult};

/// One browser test at a time: each starts its own server, driver and Chrome.
static SERIAL: Mutex<()> = Mutex::new(());

/// A child process, killed (and reaped) when dropped, also when a test panics.
pub struct Process(Child);

impl Drop for Process {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// A temporary folder, removed when dropped.
pub struct Temp(pub PathBuf);

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn on_path(name: &str) -> Option<PathBuf> {
    std::env::split_paths(&std::env::var_os("PATH")?)
        .map(|dir| dir.join(name))
        .find(|path| path.is_file())
}

/// Chrome: `KN_CHROME`, else the usual names on `PATH`, else the macOS app.
fn chrome() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("KN_CHROME") {
        return Some(PathBuf::from(path)).filter(|p| p.is_file());
    }
    let names = [
        "google-chrome",
        "google-chrome-stable",
        "chromium",
        "chromium-browser",
    ];
    names.iter().find_map(|name| on_path(name)).or_else(|| {
        let mac = PathBuf::from("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome");
        mac.is_file().then_some(mac)
    })
}

/// chromedriver: `KN_CHROMEDRIVER`, else the one `tools/e2e/chromedriver.sh` fetched, else
/// `chromedriver` on `PATH`.
fn chromedriver() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("KN_CHROMEDRIVER") {
        return Some(PathBuf::from(path)).filter(|p| p.is_file());
    }
    let cache = std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".cache")));
    cache
        .map(|dir| dir.join("kn-e2e/chromedriver"))
        .filter(|path| path.is_file())
        .or_else(|| on_path("chromedriver"))
}

fn kn() -> PathBuf {
    std::env::var_os("CARGO_BIN_EXE_kn")
        .map_or_else(|| PathBuf::from(env!("CARGO_BIN_EXE_kn")), PathBuf::from)
}

fn free_port() -> u16 {
    TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

/// `kn serve --addr 127.0.0.1:0 DIR`; returns the process and the URL it printed.
pub fn serve(dir: &Path) -> (Process, String) {
    let mut child = Command::new(kn())
        .args(["serve", "--addr", "127.0.0.1:0"])
        .arg(dir)
        .stdout(Stdio::piped())
        .spawn()
        .expect("kn serve starts");
    let stdout = child.stdout.take().unwrap();
    let process = Process(child);
    let mut line = String::new();
    BufReader::new(stdout).read_line(&mut line).unwrap();
    let url = line
        .trim()
        .rsplit(' ')
        .next()
        .unwrap()
        .trim_end_matches('/')
        .to_owned();
    assert!(
        url.starts_with("http://127.0.0.1:") && !url.ends_with(":0"),
        "{line}"
    );
    (process, url)
}

fn driver(path: &Path) -> (Process, String) {
    let port = free_port();
    let child = Command::new(path)
        .arg(format!("--port={port}"))
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("chromedriver starts");
    let process = Process(child);
    let start = Instant::now();
    while TcpStream::connect(("127.0.0.1", port)).is_err() {
        assert!(
            start.elapsed() < Duration::from_secs(20),
            "chromedriver did not listen"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
    (process, format!("http://127.0.0.1:{port}"))
}

async fn session(webdriver: &str, chrome: &Path, profile: &Path) -> WebDriverResult<WebDriver> {
    let mut capabilities = DesiredCapabilities::chrome();
    capabilities.set_binary(&chrome.to_string_lossy())?;
    let profile = format!("--user-data-dir={}", profile.display());
    let args = [
        profile.as_str(),
        "--headless=new",
        "--no-sandbox",
        "--disable-gpu",
        "--disable-dev-shm-usage",
        "--hide-scrollbars",
        "--window-size=1440,900",
        "--force-prefers-no-reduced-motion", // macOS runners reduce motion: no transitions
    ];
    for arg in args {
        capabilities.add_arg(arg)?;
    }
    WebDriver::new(webdriver, capabilities).await
}

/// Runs `test` with a headless Chrome and the URL of `kn serve` over the test decks; skips
/// (or fails, with `KN_E2E_REQUIRED`) when Chrome or chromedriver is missing.
pub fn browser_test<F, Fut>(name: &str, test: F)
where
    F: FnOnce(WebDriver, String) -> Fut,
    Fut: std::future::Future<Output = ()>,
{
    let (Some(chrome), Some(chromedriver)) = (chrome(), chromedriver()) else {
        let note = "Chrome or chromedriver not found (run tools/e2e/chromedriver.sh, or set \
KN_CHROME / KN_CHROMEDRIVER)";
        skip(name, note);
        return;
    };
    let _serial = SERIAL.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let dir = Temp(std::env::temp_dir().join(format!("kn-viewer-e2e-{name}-{}", std::process::id())));
    let _ = std::fs::remove_dir_all(&dir.0);
    std::fs::create_dir_all(&dir.0).unwrap();
    super::decks::write_decks(&dir.0);
    let (_server, url) = serve(&dir.0);
    let (_driver, webdriver) = driver(&chromedriver);
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let no_session = |error| format!("no Chrome session ({error}); is chromedriver for this Chrome?");
    runtime.block_on(async {
        let driver = match session(&webdriver, &chrome, &dir.0.join("chrome-profile")).await {
            Ok(driver) => driver,
            Err(error) => return skip(name, &no_session(error)),
        };
        // Quits Chrome also when a check panics; a failing quit alone is ignored.
        let quit = driver.run_and_quit(|driver| async move {
            test(driver, url).await;
            Ok::<(), std::convert::Infallible>(())
        });
        let _ = quit.await;
    });
}

/// A test that cannot run here: a note, or a failure when `KN_E2E_REQUIRED` is set.
fn skip(name: &str, note: &str) {
    assert!(std::env::var_os("KN_E2E_REQUIRED").is_none(), "{name}: {note}");
    // Straight to standard error, not `eprintln!`: the test harness hides captured output
    // of passing tests, and the skip should show in `make check`.
    let _ = writeln!(std::io::stderr(), "skipping browser test {name}: {note}");
}

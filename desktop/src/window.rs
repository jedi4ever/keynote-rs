//! The one viewer window: the bundled `desktop.html`, which frames the player (`index.html`)
//! and hands it decks through the player's postMessage API. Navigation away from the app's
//! own origin (a link in a deck, a redirect) is refused, so no remote page ever gets the IPC.

use tauri::{App, Url, WebviewUrl, WebviewWindowBuilder};

/// The window's label (the capability names it).
pub const MAIN: &str = "main";
/// The product name, also the window title before a deck is open.
pub const TITLE: &str = "Keynote Viewer";

/// Opens the viewer window on the bundled `desktop.html`. Tauri's own drag and drop handler
/// stays on: dropped files and package folders arrive in Rust as paths (`lib.rs`), which the
/// page could not zip or read itself.
///
/// # Errors
/// The window or webview cannot be created.
pub fn create(app: &App) -> tauri::Result<()> {
    WebviewWindowBuilder::new(app, MAIN, WebviewUrl::App("desktop.html".into()))
        .title(TITLE)
        .inner_size(1280.0, 800.0)
        .min_inner_size(640.0, 420.0)
        .on_navigation(|url| {
            let ok = allowed(url);
            if !ok {
                eprintln!("keynote-viewer: refused navigation to {}", url.scheme());
            }
            ok
        })
        .build()?;
    Ok(())
}

/// Whether the webview may show `url`: the app's assets (`tauri://localhost`, or
/// `http(s)://tauri.localhost` on Windows), `blob:` URLs the page made, and `about:blank` /
/// `about:srcdoc` (the player shows each deck in an `<iframe srcdoc>`).
#[must_use]
pub fn allowed(url: &Url) -> bool {
    match url.scheme() {
        "tauri" => url.host_str() == Some("localhost"),
        "http" | "https" => url.host_str() == Some("tauri.localhost"),
        "blob" => Url::parse(url.path()).is_ok_and(|inner| allowed(&inner)),
        "about" => url.path() == "blank" || url.path() == "srcdoc",
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok(url: &str) -> bool {
        allowed(&Url::parse(url).unwrap())
    }

    #[test]
    fn only_the_app_origin_and_its_blobs() {
        assert!(ok("tauri://localhost/desktop.html"));
        assert!(ok("tauri://localhost/index.html"));
        assert!(ok("http://tauri.localhost/index.html"));
        assert!(ok("blob:tauri://localhost/6f1c-42"));
        assert!(ok("about:srcdoc"));
        assert!(ok("about:blank"));
        assert!(!ok("https://github.com/jedi4ever/keynote-rs"));
        assert!(!ok("blob:https://example.com/1"));
        assert!(!ok("tauri://evil/index.html"));
        assert!(!ok("file:///etc/passwd"));
        assert!(!ok("javascript:alert(1)"));
        assert!(!ok("data:text/html,hi"));
    }
}

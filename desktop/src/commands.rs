//! The three commands the page may call (each needs its permission in `capabilities/`):
//! list and read the decks the user opened, and report the player's state (logged; ends a
//! launch test). There is no general file access and no way to name a path.
// Tauri hands managed state to commands as `State` by value.
#![allow(clippy::needless_pass_by_value)]

use tauri::ipc::Response;
use tauri::{AppHandle, State, WebviewWindow};

use crate::documents::{OpenedDocument, OpenedDocuments};
use crate::smoke::Smoke;
use crate::window::TITLE;

/// The decks granted since the last call.
#[must_use]
#[tauri::command]
pub fn take_opened(documents: State<'_, OpenedDocuments>) -> Vec<OpenedDocument> {
    documents.take()
}

/// The zip bytes of granted deck `id`, once, as a binary IPC response (no JSON copy); the
/// window title then names the deck.
///
/// # Errors
/// See [`OpenedDocuments::read`].
#[tauri::command]
pub async fn read_opened(
    id: u32,
    window: WebviewWindow,
    documents: State<'_, OpenedDocuments>,
) -> Result<Response, String> {
    // Async: reading (and zipping a package folder) runs off the main thread.
    let (name, bytes) = documents.read(id)?;
    eprintln!("keynote-viewer: read {name}: {} bytes", bytes.len());
    let _ = window.set_title(&format!("{name} — {TITLE}"));
    Ok(Response::new(bytes))
}

/// What the page reports: `ready` (the player listens), `opened` (it showed a deck; detail
/// `slides=N`) or `error`. Logged to stderr; in a launch test it ends the app.
#[tauri::command]
pub fn report(
    app: AppHandle,
    kind: &str,
    detail: &str,
    smoke: State<'_, Smoke>,
    documents: State<'_, OpenedDocuments>,
) {
    let kind: String = kind
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .take(20)
        .collect();
    let detail: String = detail.chars().filter(|c| !c.is_control()).take(300).collect();
    eprintln!("keynote-viewer: page {kind}: {detail}");
    if let Some(code) = smoke.exit_code(&kind, documents.has_unread()) {
        let linger = smoke.linger();
        std::thread::spawn(move || {
            std::thread::sleep(linger);
            eprintln!("keynote-viewer: smoke run done, exit {code}");
            app.exit(code);
        });
    }
}

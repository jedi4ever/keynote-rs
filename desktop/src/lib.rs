//! Keynote Viewer: the keynote-rs web player (`web/dist`, ADR 0017) as a desktop app, Tauri
//! v2 around the unchanged page. The deck is still parsed and drawn in the webview by the
//! wasm module; this crate adds what a browser cannot do: be the app for `.key` files, take
//! decks from the OS (file associations, Open With, the command line, File > Open, drag and
//! drop, macOS open events), and read package folders, which it zips in memory for the
//! player. Decisions and threat model: ADR 0018; use and builds: docs/desktop.md.

pub mod commands;
pub mod documents;
pub mod file_type;
pub mod menu;
pub mod package_zip;
pub mod smoke;
pub mod window;

use std::time::Duration;

use tauri::Manager;

use documents::OpenedDocuments;
use smoke::Smoke;

/// Starts the app; returns when the last window closes.
///
/// # Panics
/// When the webview cannot start (no `webkit2gtk` / `WebView2` runtime).
pub fn run() {
    let documents = OpenedDocuments::default();
    let base = file_type::caller_dir(
        std::env::var_os("APPIMAGE"),
        std::env::var_os("OWD"),
        std::env::var_os("PWD"),
    );
    for path in file_type::paths_from_args(std::env::args_os().skip(1), base.as_deref()) {
        if !documents.grant(&path) {
            eprintln!(
                "keynote-viewer: not a readable file or folder: {}",
                path.display()
            );
        }
    }
    let smoke = Smoke::from_env();
    smoke.arm(Duration::from_secs(90));
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(documents)
        .manage(smoke)
        .menu(menu::build)
        .on_menu_event(|app, event| menu::handle(app, &event))
        .on_window_event(|window, event| {
            // Drops on the window: files and package folders, as paths.
            if let tauri::WindowEvent::DragDrop(tauri::DragDropEvent::Drop { paths, .. }) = event {
                menu::grant_and_notify(window.app_handle(), paths.iter().cloned());
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::take_opened,
            commands::read_opened,
            commands::report
        ])
        .setup(|app| {
            window::create(app)?;
            Ok(())
        })
        .on_page_load(|_, payload| {
            eprintln!(
                "keynote-viewer: page {:?}: {}",
                payload.event(),
                payload.url().path()
            );
        })
        .build(tauri::generate_context!())
        .expect("cannot start the webview");
    app.run(on_event);
}

#[allow(clippy::needless_pass_by_value)] // the signature Tauri's run loop calls
fn on_event(app: &tauri::AppHandle, event: tauri::RunEvent) {
    // macOS: double-click, Open With and drops on the Dock icon arrive as file URLs.
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    if let tauri::RunEvent::Opened { urls } = &event {
        menu::grant_and_notify(app, urls.iter().filter_map(|u| u.to_file_path().ok()));
    }
    let _ = (app, event);
}

#[cfg(test)]
#[path = "config_test.rs"]
mod config_test;

//! The menu bar: File > Open… (zipped decks) and Open Package Folder… (decks saved as
//! folders), the platform's Edit and Window items, and on macOS the application menu.

use std::path::PathBuf;

use tauri::menu::{Menu, MenuEvent, MenuItemBuilder, PredefinedMenuItem, SubmenuBuilder};
use tauri::{AppHandle, Emitter, Manager, Runtime};
use tauri_plugin_dialog::DialogExt;

use crate::documents::OpenedDocuments;
use crate::file_type::OPEN_PANEL_EXTENSIONS;

const OPEN: &str = "open";
const OPEN_FOLDER: &str = "open-folder";
/// The event that tells the page to fetch newly granted decks.
pub const OPENED_EVENT: &str = "keynote-desktop-opened";

/// Builds the menu bar.
///
/// # Errors
/// A menu item cannot be created.
pub fn build<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<Menu<R>> {
    let open = MenuItemBuilder::with_id(OPEN, "Open…")
        .accelerator("CmdOrCtrl+O")
        .build(app)?;
    let open_folder = MenuItemBuilder::with_id(OPEN_FOLDER, "Open Package Folder…")
        .accelerator("CmdOrCtrl+Shift+O")
        .build(app)?;
    let mut file = SubmenuBuilder::new(app, "File")
        .item(&open)
        .item(&open_folder)
        .separator();
    file = if cfg!(target_os = "macos") {
        file.close_window()
    } else {
        file.quit()
    };
    let edit = SubmenuBuilder::new(app, "Edit").copy().select_all().build()?;
    let window = SubmenuBuilder::new(app, "Window")
        .minimize()
        .maximize()
        .fullscreen()
        .build()?;
    let menu = Menu::new(app)?;
    if cfg!(target_os = "macos") {
        let name = app.package_info().name.clone();
        let about = PredefinedMenuItem::about(app, None, None)?;
        let app_menu = SubmenuBuilder::new(app, name)
            .item(&about)
            .separator()
            .services()
            .separator()
            .hide()
            .hide_others()
            .show_all()
            .separator()
            .quit()
            .build()?;
        menu.append(&app_menu)?;
    }
    menu.append(&file.build()?)?;
    menu.append(&edit)?;
    menu.append(&window)?;
    Ok(menu)
}

/// Handles a click on one of our items: the native panels (non-blocking on the main
/// thread), then the picked decks are granted and the page is told.
pub fn handle<R: Runtime>(app: &AppHandle<R>, event: &MenuEvent) {
    let handle = app.clone();
    match event.id().as_ref() {
        OPEN => app
            .dialog()
            .file()
            .set_title("Open Keynote decks")
            .add_filter("Keynote decks", &OPEN_PANEL_EXTENSIONS)
            .add_filter("All files", &["*"])
            .pick_files(move |picked| {
                let paths = picked.unwrap_or_default().into_iter();
                grant_and_notify(&handle, paths.filter_map(|p| p.into_path().ok()));
            }),
        OPEN_FOLDER => app
            .dialog()
            .file()
            .set_title("Open a Keynote deck saved as a folder")
            .pick_folder(move |picked| {
                let path = picked.and_then(|p| p.into_path().ok());
                grant_and_notify(&handle, path);
            }),
        _ => {}
    }
}

/// Grants the page `paths` and tells it to fetch them ([`OPENED_EVENT`]).
pub fn grant_and_notify<R: Runtime>(app: &AppHandle<R>, paths: impl IntoIterator<Item = PathBuf>) {
    let documents = app.state::<OpenedDocuments>();
    let mut any = false;
    for path in paths {
        let granted = documents.grant(&path);
        if !granted {
            eprintln!(
                "keynote-viewer: not a readable file or folder: {}",
                path.display()
            );
        }
        any |= granted;
    }
    if any {
        if let Err(e) = app.emit(OPENED_EVENT, ()) {
            eprintln!("keynote-viewer: open: {e}");
        }
    }
}

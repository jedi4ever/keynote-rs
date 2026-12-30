//! `keynote-viewer`: the keynote-rs web player as a desktop app (docs/desktop.md).
// Release builds on Windows are GUI programs: no console window behind the viewer.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    keynote_desktop::run();
}

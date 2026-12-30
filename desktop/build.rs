//! Tauri build step: embeds `tauri.conf.json` and the capabilities, and declares the app's
//! own three commands so that each one needs a permission in `capabilities/` (none is open
//! by default; ADR 0018).

fn main() {
    let manifest = tauri_build::AppManifest::new().commands(&["take_opened", "read_opened", "report"]);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(manifest))
        .expect("tauri build step (tauri.conf.json, capabilities/)");
}

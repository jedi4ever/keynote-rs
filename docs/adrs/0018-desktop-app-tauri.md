# 0018. Desktop app: Tauri around the web player

Status: accepted (2026-12-30)

## Context

People who still have Keynote decks but no Mac (or no Keynote) want to double-click a `.key`
file and see it, without a terminal (`kn`), a server (`kn serve`) or a web page. The static web
player (`web/dist`, ADR 0017) already reads and draws a deck fully client-side, with the same
viewer as `kn serve`. What a browser cannot do is be the app for `.key` files, take a file from
the OS, or read a deck saved as a package folder (Keynote 1 to 5): the page asks people to zip
those first. ADR 0017 kept the player ready for a desktop shell (relative paths, classic
scripts). The sibling project clarisworks-rs ships the same kind of app (its ADR 0043); its
layout, scripts and release jobs are reused here.

## Options

| Option | Size | `.key` association, folders | Notes |
| --- | --- | --- | --- |
| **Tauri v2** around `web/dist` | system webview, a few MB of Rust | yes, from Rust | the page stays as it is; the webview differs per OS |
| PWA | none | File Handling API in Chromium only; no folders | needs hosting; Pages is not enabled (private repository) |
| Electron | ~100 MB+ | yes | Node in the app widens the attack surface; ten times the size |
| Native GUI (egui, AppKit, GTK) | ~10–20 MB | yes | a second viewer to write and keep equal to `viewer.js` |

## Decision

1. **Tauri v2 (2.13.1, pinned exactly)** in `desktop/`: crate `keynote-desktop`, binary
   `keynote-viewer`, product *Keynote Viewer*, identifier `io.github.jedi4ever.keynote-viewer`.
   Its own cargo workspace and `Cargo.lock`, excluded from the root workspace, so `make check`
   builds without webkit2gtk; `make check` still runs rustfmt on `desktop/`, shellcheck on its
   scripts and the host page's node tests (`desktop-static`).
2. **The player is unchanged.** `scripts/build-desktop-frontend.sh` copies `web/dist` byte for
   byte (it checks with `diff`) and adds `desktop/frontend/`: `desktop.html` frames
   `index.html` and `desktop.js` hands it decks through the player's own postMessage API
   (`keynote:ready`, then `{type: "keynote:open", name, bytes}`, answered by
   `keynote:opened {slides}`; docs/embedding.md). Only the host page knows `window.__TAURI__`;
   in a browser it is just the player in a frame. The player's meta CSP stays.
3. **Opening decks** (all in Rust, which grants the page one read per deck): command-line paths
   (Linux and Windows file associations, *Open With*), `RunEvent::Opened` (macOS), File >
   Open… (`.key`, `.zip`) and Open Package Folder…, and drag and drop through Tauri's native
   handler (it gives paths, also of folders; the page's own drop zone is not reached). A
   package folder is zipped in memory (stored, one top-level folder, as Finder's *Compress*),
   capped at 512 MiB, 100,000 files and 32 levels, symbolic links skipped.
4. **File types**: `.key` with MIME type `application/vnd.apple.keynote` (shared-mime-info's
   type for `*.key`, alias `application/x-iwork-keynote-sffkey`) in the .deb's desktop entry,
   Windows file association, and on macOS
   imported UTIs `com.apple.iwork.keynote.sffkey` (file) and `com.apple.iwork.keynote.key`
   (package, conforms to `com.apple.package`) in `desktop/Info.plist`. Rank *Alternate*: the app
   does not take over decks from Keynote.
5. **Security.** Decks are untrusted; the page is code we ship. A deck that compromised the page
   should still read no file the user did not open, and write none.
   - No remote content: assets are embedded (`frontendDist`, no `devUrl`); the window refuses
     navigation to anything but the app origin, its `blob:` URLs and `about:blank`/`srcdoc`.
   - CSP header: the player's policy, without `https:` in `connect-src` (the app is offline;
     `?src=` cannot fetch) and with the IPC endpoints (a unit test compares it with
     `web/src/index.html`); Tauri may not rewrite `style-src`; `freezePrototype` on.
   - Capabilities: `core:event:allow-listen/unlisten` and three own commands, `take_opened`,
     `read_opened(id)` and `report`; no fs, shell, http, opener or dialog permission (the
     dialog plugin is used from Rust only). `build.rs` declares the commands, so each needs
     its permission; a unit test pins the list.
   - The page never names a path: `read_opened` returns the bytes of a granted deck once.
   Residual risks: a compromised page can read the decks the user opened (it shows them
   anyway); the system webview's own bugs are fixed by OS updates, not by us.
6. **Builds.** `release.yml` builds `web/dist` once (`web` job) and the installers on
   `macos-latest` (universal `.app` + `.dmg`, ad-hoc signed unless the `APPLE_*` secrets exist),
   `ubuntu-22.04` (`.deb`, AppImage) and `windows-latest` (`.msi`, NSIS), runs rustfmt, clippy
   and the unit tests, and a launch test with a public corpus deck (gating on Linux), and
   `publish` attaches them to the same release. `scripts/desktop-docker.sh` does the Linux part
   on machines without webkit2gtk: an Ubuntu 22.04 base tree in a directory, bind-mounted into
   a throw-away container of the small alpine image, so that WebKitGTK, Rust and the build stay
   on the chosen disk instead of Docker's image store.
7. **Licences**: `desktop/deny.toml` is the root policy plus named MPL-2.0 exceptions in
   Tauri's tree (`option-ext` linked; the cssparser family at build time only). The library
   crates stay free of MPL-2.0 (ADR 0014). The app's crate licences ship in
   `THIRD-PARTY-LICENSES-desktop.md`.

## Consequences

- One player for browser and desktop; a fix to the page ships in both.
- The webview differs per OS (WKWebView, WebView2, WebKitGTK); fonts come from the system.
- Unsigned builds meet Gatekeeper and SmartScreen (docs/desktop.md); signing needs an Apple
  Developer ID and a Windows certificate, both left as hooks.
- No single-instance handling: on Linux and Windows a second double-click starts a second
  window. The player's *Markdown* link is a `blob:` download; whether it saves depends on the
  webview (not tested yet; a native Save As like clarisworks-rs's would be a later step).
- macOS and Windows bundles are first built by CI after merge (a tag or a manual run).

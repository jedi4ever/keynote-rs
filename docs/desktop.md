# Desktop app: Keynote Viewer

The web player ([web-player.md](web-player.md)) as an app for macOS, Linux and Windows:
double-click a Keynote deck and it opens, offline. Decks are read and drawn in the app's web
view by the same WebAssembly module and viewer as in the browser; the app adds file
associations, the native Open panel, drag and drop of files and package folders, and the
command line. Decisions, alternatives and threat model:
[ADR 0018](adrs/0018-desktop-app-tauri.md).

## Install

Each `v*` release has the installers (built by `.github/workflows/release.yml`):

| OS | File | Notes |
| --- | --- | --- |
| macOS 11+ (Apple Silicon and Intel) | `keynote-viewer-<tag>-macos-universal.dmg` (or `.app.tar.gz`) | drag *Keynote Viewer* to Applications; first start: see Gatekeeper below |
| Linux x86_64 (Debian, Ubuntu) | `keynote-viewer-<tag>-linux-amd64.deb` | `sudo apt install ./keynote-viewer-*.deb`; pulls in `libwebkit2gtk-4.1-0` |
| Linux x86_64 (other) | `keynote-viewer-<tag>-linux-x86_64.AppImage` | `chmod +x` and run; no file association |
| Windows 10/11 x64 | `keynote-viewer-<tag>-windows-x64-setup.exe` (per user) or `.msi` | uses the WebView2 runtime of Windows 11 (the installer fetches it on 10); SmartScreen warns about the unsigned installer: *More info > Run anyway* |

`SHA256SUMS` in the release lists every file: `shasum -a 256 -c SHA256SUMS --ignore-missing`.

### macOS: Gatekeeper

Release builds are ad-hoc signed, not signed with an Apple Developer ID or notarized (until
the maintainer adds the signing secrets, below). macOS then refuses the first start ("cannot
be opened because the developer cannot be verified" or "is damaged"). Once per install:

- **Right-click** (or Ctrl-click) *Keynote Viewer* in Applications > **Open** > **Open**; or
- macOS 15 and later: try to open it, then **System Settings > Privacy & Security** >
  *Keynote Viewer was blocked* > **Open Anyway**; or
- in a terminal: `xattr -dr com.apple.quarantine "/Applications/Keynote Viewer.app"`.

## Using it

Everything in [web-player.md](web-player.md#what-it-does) works the same: arrow keys,
`G` grid, `P` present, `N` notes, `I` info, pictures zoom on click, movies play. In addition:

- **Double-click** a `.key` file, or *Open With > Keynote Viewer*. The app registers as an
  *alternate* handler: where Keynote is installed it keeps the decks; choose the viewer once
  with *Get Info > Open with > Change All* (macOS) or *Open with > Choose another app >
  Always* (Windows, Linux file managers).
- **Decks saved as folders** (packages, common for Keynote 1 to 5) open as they are: the app
  zips them in memory for the player (no need to *Compress* them first as in the browser).
  On macOS Finder shows them as one document when no other app claims the type.
- **File > Open…** (`Ctrl+O` / `Cmd+O`): `.key` and `.zip` files, several at once.
  **File > Open Package Folder…** (`Ctrl+Shift+O` / `Cmd+Shift+O`): a deck saved as a folder.
- **Drag and drop** files or package folders onto the window.
- **Command line**: `keynote-viewer DECK...` (Linux, Windows); on macOS
  `open -a "Keynote Viewer" DECK`.
- The window title names the open deck. The app opens no web links and fetches nothing: the
  player's `?src=` and links to other sites do nothing inside it.

## Building from source

The app is the crate `keynote-desktop` in `desktop/` (its own cargo workspace and
`Cargo.lock`, excluded from the root workspace, so `make check` needs no webkit2gtk):

| Path | What |
| --- | --- |
| `desktop/src/lib.rs` | builder: plugins, menu, drops, commands, window, macOS open events |
| `desktop/src/documents.rs` | decks the user opened: granted by id, read once |
| `desktop/src/package_zip.rs` | a package folder as stored zip bytes, with caps |
| `desktop/src/commands.rs` | the three commands the page may call |
| `desktop/src/menu.rs`, `window.rs` | menu bar and Open panels; the window and its navigation allow-list |
| `desktop/src/file_type.rs`, `smoke.rs` | registered extension, command-line paths; launch tests |
| `desktop/frontend/` | the host page: frames the player and hands it decks (postMessage) |
| `desktop/tauri.conf.json`, `capabilities/`, `Info.plist` | bundle, CSP, permissions, file types |
| `desktop/icons/` | from `icon-source.png` (drawn by `tools/desktop/draw_icon.py`) with `tauri icon` |

```sh
scripts/build-web.sh     # web/dist (docs/web-player.md)
make desktop-check       # desktop/dist (web/dist + the host page); rustfmt, clippy, unit tests
make desktop             # installers for this OS into desktop/target/release/bundle/
make desktop-deny        # licences of the app's dependencies (desktop/deny.toml)
```

`make desktop` runs the Tauri CLI 2.13.1 through `npx` (Node 20+); `TAURI="cargo tauri"`
uses an installed `cargo install tauri-cli --version 2.13.1 --locked`. Per OS:

- **Linux**: `sudo apt install libwebkit2gtk-4.1-dev libayatana-appindicator3-dev
  librsvg2-dev libxdo-dev patchelf` (Ubuntu 22.04, Debian 12 or later).
- **macOS**: Xcode Command Line Tools; for a universal app `rustup target add
  aarch64-apple-darwin x86_64-apple-darwin`, then `cd desktop && npx @tauri-apps/cli@2.13.1
  build --target universal-apple-darwin`. Linux cannot build the macOS app (WebKit needs the
  Apple SDK); CI does.
- **Windows**: Visual Studio Build Tools (C++), WebView2; run the scripts from Git Bash with
  `PYTHON=python`.

### Without webkit2gtk: Docker

`scripts/desktop-docker.sh` builds, lints, bundles and launch-tests the Linux app in Docker.
It unpacks a checksum-pinned Ubuntu 22.04 base tree into `KEYNOTE_DESKTOP_BUILD_DIR` (default
`target/desktop-build`) and bind-mounts it as `/usr`, `/etc`, `/var` and `/opt` of throw-away
containers of the small `alpine` image: WebKitGTK, Rust, Node, caches and the build stay in
that folder on a disk you choose, not in Docker's image store. Containers are capped with
`--cpus` (`KEYNOTE_DESKTOP_CPUS`, default 6, also cargo's `-j`).

```sh
KEYNOTE_DESKTOP_BUILD_DIR=/big/disk/desktop-build scripts/desktop-docker.sh all
# steps: setup, web, check, bundle, launch; icons; clean
```

`launch` (`scripts/desktop-launch-test.sh`, needs `make corpus`) starts the app under Xvfb
the way a file manager does, with `KEYNOTE_VIEWER_SMOKE=1`: the binary from the `.deb` with a
zipped deck (`Keynote/9/images.key`) and with a package folder (`Keynote/2/images.key`), the
AppImage with the zipped deck, and the app without a deck. Each must report the player's
answer (`page opened: slides=6`, or `page ready`) and exit 0; a screenshot of each lands in
`BUILD_DIR/out/launch-*.png`, next to the bundles. `clean` removes the folder (its files
belong to root, so through a container) and `desktop/target`, `desktop/dist`, `desktop/gen`.

Measured on the test box (6 CPUs): the provisioned base tree is about 1.1 GB on disk
(compressed ZFS), cargo and npm caches 0.3 GB, `desktop/target` 1.4 GB; the `.deb` is
2.96 MiB (a 7.1 MiB binary), the AppImage 77.5 MiB (it carries WebKitGTK).

### Signing (hooks, not active)

The `desktop` job in `release.yml` signs and notarizes the macOS app when these repository
secrets exist; without them it signs ad hoc:

| Secret | What |
| --- | --- |
| `APPLE_CERTIFICATE` | the Developer ID Application certificate as a base64 `.p12` |
| `APPLE_CERTIFICATE_PASSWORD` | its password |
| `APPLE_SIGNING_IDENTITY` | e.g. `Developer ID Application: Name (TEAMID)` |
| `APPLE_ID`, `APPLE_PASSWORD`, `APPLE_TEAM_ID` | notarization (an app-specific password) |

Windows signing needs a code-signing certificate and `bundle.windows.certificateThumbprint`
(or a `signCommand`) in `tauri.conf.json`; not set up.

## Security model

Decks are untrusted input; the page is code we ship (ADR 0018 has the full list).

- **Offline, own pages only.** The page and the wasm module are embedded in the binary; the
  window refuses navigation to anything but the app's origin, its `blob:` URLs and
  `about:blank`/`about:srcdoc`. The CSP is the web player's without network access
  (`connect-src` has only the app and its IPC).
- **No file access from the page.** It has no fs, shell, http, opener or dialog permission. It
  may call three commands: `take_opened` (the decks the user opened since the last call: an id
  and a name), `read_opened(id)` (that deck's zip bytes, once) and `report` (logs the player's
  state). Only the user's own actions grant a deck: double-click, Open With, the Open panels,
  a drop, the command line.
- **Caps.** A deck is at most 512 MiB, as in the player; a package folder at most 100,000
  files and 32 levels deep, and symbolic links in it are not followed.
- **Same parser as everywhere.** The deck goes through the player's postMessage checks and the
  same wasm parser and renderer as a dropped file in the browser.

## Tests

- `make check` (`desktop-static`): rustfmt of `desktop/`, shellcheck of the scripts, and
  `desktop/test/host.test.js` (decks wait for `keynote:ready`, the message shape, answers
  become reports, later opens, IPC byte shapes, no Tauri in a browser).
- `make desktop-check` / CI / `scripts/desktop-docker.sh check`: the Rust unit tests: grants
  are read once, unknown ids refused, package folders zipped with caps and without following
  links, display names the player accepts, command-line paths, the navigation allow-list,
  launch-test exit codes, and that the CSP, capabilities, extension and version agree with
  the rest of the repository.
- Launch tests: `scripts/desktop-docker.sh launch` (above) and CI (Linux gating, macOS and
  Windows best effort).

# 0017. Static web player and embedding

Status: accepted (2026-12-30)

## Context

People want to look at a Keynote deck without Keynote, a Mac or installing `kn`; site owners
want to show a deck on their own pages. A server that converts decks would see every file and
cost money to run. The reader and the HTML renderer are plain Rust with no system
dependencies, so they compile to WebAssembly. The sibling project clarisworks-rs publishes a
static viewer the same way (its ADR 0032 and 0050); its patterns are reused here. A desktop
shell (Tauri) will later wrap the same folder unchanged.

## Decision

- **`crates/keynote-wasm`**: thin `#[wasm_bindgen]` wrappers (`Deck`, `mimeType`,
  `maxFileBytes`, `version`) over a plain Rust module (`player.rs`) that is tested natively.
  Every entry point opens with `open_bytes_with(bytes, &Limits::default())` and refuses files
  over 512 MiB. Only the slides' own media entries are handed out (`entryBytes`). The only new
  dependency is `wasm-bindgen` (MIT/Apache-2.0), pinned in `Cargo.lock`; the build requires
  `wasm-bindgen-cli` at that exact version. `docs/javascript.md` documents every export, and a
  test fails when one is missing.
- **`web/`**: one `index.html`, classic scripts only (`wasm-bindgen --target no-modules`),
  every path relative. So `web/dist` works on GitHub Pages under `/keynote-rs/`, on any
  static server, from `file://` (the module is then loaded from a base64 copy, because
  `fetch` cannot read local files) and inside a desktop shell's custom protocol, with no
  change. A shell could be detected through `window.__TAURI__`; the page does not need to.
- **Same viewer as `kn serve`**: the deck page is `keynote-render`'s slide HTML, `STYLE` and
  `VIEWER_CSS` with `kn serve`'s toolbar (without its file browser and export), driven by the
  unchanged `crates/keynote-render/src/viewer.js` that the build copies. Each deck is shown in
  a new `<iframe srcdoc>` so every deck gets a fresh `viewer.js` (it binds document-wide
  listeners once). Media are `blob:` URLs made from the deck's bytes; the Rust side drops any
  URL that is not `blob:` (it renders `data:,` instead).
- **Nothing leaves the browser.** No upload, analytics or cookies. Content-Security-Policy in a
  `<meta>` tag (GitHub Pages cannot send headers): scripts only from the player's origin plus
  `wasm-unsafe-eval`, images and media only `blob:`/`data:`, `connect-src 'self' https:` for
  `?src=`, no inline scripts. The deck page carries its own, stricter policy.
- **Embedding**: `?src=` (https only, at most 2048 characters, no user name or password,
  fetched with `credentials: "omit"`, `no-referrer`, CORS mode, capped at 512 MiB before and
  while reading), `?slide=N`, `?embed=1` (minimal chrome). A `<keynote-player>` custom element
  (`embed.js`) draws a sandboxed iframe (`allow-scripts allow-same-origin allow-downloads
  allow-popups allow-popups-to-escape-sandbox`, `allow="fullscreen"`). Hosts without CORS
  send bytes by `postMessage` (`keynote:open`); the player answers only `keynote:ready`,
  `keynote:opened {slides}` or `keynote:failed`, never deck content.
- **Publishing**: `.github/workflows/pages.yml` builds on pushes to `main` that touch the
  player (or by hand) and deploys with `actions/deploy-pages`. The owner enables Pages
  (Source: GitHub Actions); on a private repository that needs a paid plan and publishes the
  site (only the player, never a deck) publicly.

## Consequences

- The module is about 0.56 MB (0.26 MB gzipped) after `wasm-opt -Oz`; `web/dist` is about
  1.5 MB including the base64 copy for `file://`.
- `.key` packages (folders, common for Keynote 2 to 5) cannot be dropped as such: the page
  says to zip them first (Finder: Compress). Zips with one top-level folder open as they are
  (the package reader strips it).
- Fonts come from the reader's computer, as in `kn serve`.
- `scripts/web_smoke.py` (`make web-smoke`) proves a build in headless Chrome: a host page on
  one origin posts a public corpus deck to the player on another, over http and `file://`,
  and the player reports the slide frames in its DOM; `?src=http:` is refused.

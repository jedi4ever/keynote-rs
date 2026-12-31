# Web player

A static page that plays Keynote decks in the browser: the keynote-rs reader and HTML renderer
compiled to WebAssembly (ADR 0017). No server: the deck is read and drawn in the reader's tab
and never uploaded. Embedding it on other sites: [embedding.md](embedding.md); its JavaScript
API: [javascript.md](javascript.md).

## What it does

- Drop or pick a `.key` file (or a `.zip` of one). A deck saved as a package is a folder, not
  a file (common for Keynote 2 to 5): zip it first (Finder: right-click, *Compress*) and drop
  the `.zip`; the page says so when a folder is dropped.
- The slides look and behave as in `kn serve`: the same HTML, styles and
  `crates/keynote-render/src/viewer.js`. Keys: `→` `↓` `Space` `PageDown` next, `←` `↑`
  `PageUp` previous, `Home`/`End`, `G` grid, `P` present (full screen), `Esc` leaves it, `T`
  Keynote's thumbnails, `D` Keynote's thumbnail over the slide as a difference (again: a 50%
  onion skin, again: off), `H` skipped slides, `I` info pane, `N` speaker notes, `C` comment
  markers (the info pane lists the comments with author and time). Pictures zoom on
  click; movies play from the deck.
- Pictures and movies are `blob:` URLs made from the deck's bytes (TIFF as PNG). *Markdown*
  downloads the deck as Markdown; *open another deck…* replaces it.
- PDF pictures (vector art) are drawn as PNG here too; the rasteriser is most of the
  module's size ([ADR 0029](adrs/0029-pdf-pictures-in-the-web-player.md)).
- Parameters: `?src=` (an `https://` deck to fetch), `?slide=N` (first slide shown),
  `?embed=1` (minimal chrome): see [embedding.md](embedding.md).

## Build

Needs the Rust toolchain of the workspace, the wasm target and `wasm-bindgen-cli` at exactly
the version in `Cargo.lock` (the script checks and prints the install command):

```sh
rustup target add wasm32-unknown-unknown
cargo install --locked wasm-bindgen-cli --version "$(sed -n '/^name = "wasm-bindgen"$/{n;s/^version = "\(.*\)"$/\1/p;}' Cargo.lock)"
make web          # scripts/build-web.sh -> web/dist (not committed)
```

`wasm-opt` (Binaryen) is optional: when it is on `PATH` the module is optimised with `-Oz`
(about 0.56 MB, 0.26 MB gzipped); without it the build notes that and keeps the larger
module. The Pages workflow downloads a checksum-pinned Binaryen.

`web/dist` holds `index.html` (the one entry page), `style.css`, `app.js`, `lib/*.js`,
`embed.js`, `viewer.js` (copied from `keynote-render`), `pkg/` (the module, its glue, and a
base64 copy of the module for `file://`), `LICENSE`, `NOTICE` and
`THIRD-PARTY-LICENSES.md` (the crates compiled into the module).

Every path in it is relative, and it uses classic scripts only, so the folder works as it is
from any URL path, from `file://` and inside a desktop shell's custom protocol.

## Run locally

```sh
make web
python3 -m http.server -d web/dist 8000    # then open http://localhost:8000/
```

Or open `web/dist/index.html` directly (`file://`): the page then loads the module from
`pkg/keynote_wasm_bg.wasm.js`, because browsers do not let pages `fetch` local files.

## Tests

- `make test-web`: Node 18+ unit tests (`web/test/`): URL parameters, the remote fetch
  (credentials, referrer, size cap), message shapes, the embed script, relative paths.
- `make lint-web`: every script parses.
- `cargo test -p keynote-wasm`: the deck model (info, media entries, page HTML, URL
  filtering) on decks built in memory, and that `docs/javascript.md` names every export.
- `make web-smoke`: builds `web/dist` and loads it in headless Chrome (`google-chrome`, or
  `--chrome PATH`). A host page on one local origin embeds the player from another and posts a
  public corpus deck (`corpus/libetonyek-test/testset/Keynote/2/images.key`, zipped in
  memory like Finder does; `make corpus` fetches it); the player must report 6 slide frames in
  its DOM. The same runs from `file://`, and `?src=http://…` must be refused. Output:

  ```text
  http: keynote:opened slides=6
  file://: keynote:opened slides=6
  ?src=http: refused
  ```

## Publish (GitHub Pages)

`.github/workflows/pages.yml` builds `web/dist` on every push to `main` that touches the
player or what it is built from, and on demand (*Run workflow*), then deploys it with
`actions/deploy-pages` to `https://jedi4ever.github.io/keynote-rs/`.

Before the first deploy the repository owner enables Pages: *Settings → Pages → Source:
GitHub Actions*. Until then the deploy job fails while the build job still proves the
folder builds. The repository is private: Pages for a private repository needs a paid plan
(GitHub Pro, Team or Enterprise), and the published site is public even then. Only the player
is published, never a deck.

Any other static host works the same way: copy `web/dist` as it is.

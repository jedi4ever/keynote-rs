# JavaScript API of the wasm module

`crates/keynote-wasm` compiled with `wasm-bindgen` (ADR 0017). The web player uses it; other
pages can too. Every export parses with `Limits::default()` and refuses files over 512 MiB.
A test (`crates/keynote-wasm/tests/javascript_doc_test.rs`) fails when an export is missing
here.

## Loading

`scripts/build-web.sh` writes `web/dist/pkg/keynote_wasm.js` (glue, `--target no-modules`:
a classic script that defines the global `wasm_bindgen`) and `keynote_wasm_bg.wasm`:

```html
<script src="pkg/keynote_wasm.js"></script>
<script>
  wasm_bindgen({ module_or_path: "pkg/keynote_wasm_bg.wasm" }).then(() => {
    const { Deck, version } = wasm_bindgen;
    console.log(version());
  });
</script>
```

`module_or_path` also takes the module's bytes (a `Uint8Array`), as the player does under
`file://`. For ES modules or Node, run `wasm-bindgen --target web` or `--target nodejs` on
`target/wasm32-unknown-unknown/wasm-web/keynote_wasm.wasm` instead.

## `Deck`

`new Deck(bytes)` opens a zipped `.key` file (`bytes` a `Uint8Array`, copied into the module).
It throws an `Error` for an empty file, one over the limit, or one that is not a Keynote deck.
Call `.free()` when done: the deck holds the file's bytes in wasm memory.

| Member | Returns | What |
| --- | --- | --- |
| `` `.slideCount` `` | number | slides, skipped ones included (a getter) |
| `info()` | string (JSON) | `{"generation":"apxl1"\|"apxl2"\|"iwa","slides","skipped","masters","width","height","media"}`; `width`/`height` in points, `null` when the file stores no size |
| `usedEntries()` | string\[] | the package entries the slides load (pictures, movies, posters, background pictures, Keynote thumbnails), sorted |
| `entryBytes(name)` | `Uint8Array` | the bytes of one of `usedEntries()`; throws for any other name |
| `playerPage(title, urls)` | string | the whole player page (toolbar, slides, info and notes panes, `<script src="viewer.js">`, its own CSP); the URL at index *i* of `urls` belongs to entry *i* of `usedEntries()` |
| `slideHtml(index, urls)` | string | one slide's frame (`index` from 0; empty out of range), URLs as for `playerPage` |
| `markdown(title)` | string | the deck as Markdown under `# title`, pictures named by their entry |

Only `blob:` URLs are used (what `URL.createObjectURL` returns); any other value, or a
missing one, renders as `data:,` (nothing), so a page cannot make a deck load a URL from the
network. Typical use:

```js
const deck = new Deck(new Uint8Array(await file.arrayBuffer()));
const urls = deck.usedEntries().map((entry) =>
  URL.createObjectURL(new Blob([deck.entryBytes(entry)], { type: mimeType(entry) })));
const page = deck.playerPage("My talk", urls);
deck.free();
frame.srcdoc = page; // with viewer.js next to the embedding page
```

## Functions

| Function | Returns | What |
| --- | --- | --- |
| `mimeType(entry)` | string | the MIME type for an entry name (`image/png`, `video/quicktime`, …), as `kn serve` sends |
| `maxFileBytes()` | number | the largest file `new Deck` accepts (536870912) |
| `version()` | string | the crate version the module was built from |

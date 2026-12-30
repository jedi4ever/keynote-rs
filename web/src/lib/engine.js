/* The player's engine (ADR 0017): loads the wasm module once and turns a deck's bytes into
   the player page: media entries become blob: URLs (nothing is uploaded or fetched), the
   page is keynote-wasm's playerPage(). Relative paths only, so web/dist works from any
   folder: GitHub Pages, a local server, file:// or a desktop shell's custom protocol. */
(function (root) {
  "use strict";
  const WASM = "pkg/keynote_wasm_bg.wasm";
  // file:// pages cannot fetch() files next to them, so the build also writes the module
  // as base64 in a classic script; it is loaded only there (about a third larger).
  const WASM_INLINE = "pkg/keynote_wasm_bg.wasm.js";
  let loading = null;

  function loadScript(src) {
    return new Promise((resolve, reject) => {
      const script = document.createElement("script");
      script.src = src;
      script.onload = resolve;
      script.onerror = () => reject(new Error(`could not load ${src}`));
      document.head.appendChild(script);
    });
  }

  function base64Bytes(text) {
    const binary = atob(text);
    const bytes = new Uint8Array(binary.length);
    for (let i = 0; i < binary.length; i += 1) bytes[i] = binary.charCodeAt(i);
    return bytes;
  }

  async function moduleSource() {
    if (location.protocol === "file:") {
      await loadScript(WASM_INLINE);
      return base64Bytes(root.KEYNOTE_WASM_BASE64);
    }
    return new URL(WASM, document.baseURI);
  }

  /** The wasm exports (wasm-bindgen's no-modules global), loaded once. */
  function api() {
    if (!loading) {
      loading = moduleSource()
        // wasm-bindgen's no-modules glue declares a global `let wasm_bindgen` (not a
        // property of window).
        .then((source) => wasm_bindgen({ module_or_path: source })) // eslint-disable-line no-undef
        .then(() => wasm_bindgen); // eslint-disable-line no-undef
      loading.catch(() => { loading = null; });
    }
    return loading;
  }

  /** A deck's title from its file name: `talk.key` / `talk.key.zip` -> `talk`. */
  function titleOf(name) {
    return String(name || "deck").replace(/(\.zip)$/i, "").replace(/(\.key)$/i, "") || "deck";
  }

  /**
   * Opens `bytes` (Uint8Array) named `name`: {page, info, urls, markdown}. `urls` are the
   * blob: URLs made for the media (revoke them with release()). Throws for a bad file.
   */
  async function openDeck(name, bytes) {
    const wasm = await api();
    const deck = new wasm.Deck(bytes);
    const made = [];
    try {
      const title = titleOf(name);
      // urls[i] belongs to usedEntries()[i]; "" for an entry the package cannot hand out
      // (the slide then shows nothing there).
      const urls = deck.usedEntries().map((entry) => {
        try {
          const blob = new Blob([deck.entryBytes(entry)], { type: wasm.mimeType(entry) });
          const url = URL.createObjectURL(blob);
          made.push(url);
          return url;
        } catch (e) {
          return "";
        }
      });
      const page = deck.playerPage(title, urls);
      const markdown = deck.markdown(title);
      const info = JSON.parse(deck.info());
      return { title, page, info, markdown, urls: made };
    } catch (error) {
      made.forEach((url) => URL.revokeObjectURL(url));
      throw error;
    } finally {
      deck.free();
    }
  }

  /** Revokes the blob: URLs of an opened deck. */
  function release(opened) {
    for (const url of (opened && opened.urls) || []) URL.revokeObjectURL(url);
  }

  root.KeynoteEngine = { api, openDeck, release, titleOf };
})(this);

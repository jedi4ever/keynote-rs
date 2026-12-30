//! WebAssembly bindings for the static web player (`web/`, ADR 0017): hand a zipped `.key`
//! file's bytes in, get the deck's info, media entries, slide HTML and Markdown out.
//! Every entry point parses under `Limits::default()` (the bytes come from users' files)
//! and refuses files over [`MAX_FILE_BYTES`]. The JavaScript API is in `docs/javascript.md`.
//!
//! The logic lives in [`player`] (plain Rust, tested natively); the functions here only
//! convert errors and types for JavaScript.

#![warn(missing_docs)]

pub mod json;
pub mod player;
pub mod player_page;

pub use player::{media_urls, PlayerDeck, MAX_FILE_BYTES};

use wasm_bindgen::prelude::*;

/// An opened deck: parse once, then ask for each output.
#[wasm_bindgen]
pub struct Deck {
    inner: PlayerDeck,
}

#[wasm_bindgen]
impl Deck {
    /// Opens the bytes of a zipped `.key` file (a `Uint8Array`).
    ///
    /// # Errors
    /// Throws for an empty or too large file, or one that is not a Keynote deck.
    #[wasm_bindgen(constructor)]
    pub fn new(bytes: Vec<u8>) -> Result<Deck, JsError> {
        PlayerDeck::open(bytes)
            .map(|inner| Deck { inner })
            .map_err(|e| JsError::new(&e))
    }

    /// The number of slides, skipped ones included.
    #[wasm_bindgen(getter, js_name = slideCount)]
    #[must_use]
    pub fn slide_count(&self) -> usize {
        self.inner.slide_count()
    }

    /// The deck's info as a JSON string (generation, slides, skipped, masters, width,
    /// height, media).
    #[must_use]
    pub fn info(&self) -> String {
        self.inner.info_json()
    }

    /// The package entries the slides load, sorted (an array of strings).
    #[wasm_bindgen(js_name = usedEntries)]
    #[must_use]
    pub fn used_entries(&self) -> Vec<String> {
        self.inner.used_entries().to_vec()
    }

    /// The bytes of one entry from `usedEntries()` (a `Uint8Array`).
    ///
    /// # Errors
    /// Throws for any other name, or an entry the package cannot read.
    #[wasm_bindgen(js_name = entryBytes)]
    pub fn entry_bytes(&mut self, name: &str) -> Result<Vec<u8>, JsError> {
        self.inner.entry_bytes(name).map_err(|e| JsError::new(&e))
    }

    /// The player page for the deck: `urls[i]` is the `blob:` URL of `usedEntries()[i]`
    /// (other URLs are dropped).
    #[wasm_bindgen(js_name = playerPage)]
    #[must_use]
    #[allow(clippy::needless_pass_by_value)] // wasm-bindgen passes arrays of strings by value
    pub fn player_page(&self, title: &str, urls: Vec<String>) -> String {
        self.inner.page_html(title, &urls)
    }

    /// One slide's frame (index from 0), URLs as for `playerPage`.
    #[wasm_bindgen(js_name = slideHtml)]
    #[must_use]
    #[allow(clippy::needless_pass_by_value)] // wasm-bindgen passes arrays of strings by value
    pub fn slide_html(&self, index: usize, urls: Vec<String>) -> String {
        self.inner.slide_html(index, &urls)
    }

    /// The deck as Markdown under the heading `title`.
    #[must_use]
    pub fn markdown(&self, title: &str) -> String {
        self.inner.markdown(title)
    }
}

/// The MIME type for a package entry name (`image/png`, `video/quicktime`, ...).
#[wasm_bindgen(js_name = mimeType)]
#[must_use]
pub fn mime_type(entry: &str) -> String {
    // `entryBytes` hands TIFFs over as PNG.
    let kind = keynote::mime_type(entry);
    if kind == "image/tiff" { "image/png" } else { kind }.to_owned()
}

/// The largest file the player opens, in bytes.
#[wasm_bindgen(js_name = maxFileBytes)]
#[must_use]
pub fn max_file_bytes() -> f64 {
    // 512 MiB is exact in an f64.
    #[allow(clippy::cast_precision_loss)]
    let bytes = MAX_FILE_BYTES as f64;
    bytes
}

/// The crate version the module was built from.
#[wasm_bindgen]
#[must_use]
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_owned()
}

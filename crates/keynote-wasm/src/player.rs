//! The deck the web player shows: opened once from the file's bytes under
//! `Limits::default()`, then asked for its info, media entries, slide HTML and Markdown.
//! Plain Rust (tested natively); `lib.rs` only wraps it for JavaScript.

use std::collections::BTreeMap;

use keynote::{open_bytes_with, Limits, Presentation};

use crate::json::JsonObject;
use crate::player_page::player_page;

/// The largest file the player opens: 512 MiB. A wasm32 module has at most 4 GiB of memory
/// and the bytes are held while slides render, so the cap sits well below it.
pub const MAX_FILE_BYTES: usize = 512 << 20;

/// What a media entry renders as when the page gave no usable URL for it: an empty `data:`
/// URL, which loads nothing (an empty `src` would load the page itself).
pub const MISSING_MEDIA_URL: &str = "data:,";

/// An opened deck and the package entries its slides load.
pub struct PlayerDeck {
    deck: Presentation,
    entries: Vec<String>,
}

impl PlayerDeck {
    /// Opens a zipped `.key` file held in memory with `Limits::default()`.
    ///
    /// # Errors
    /// Empty input, input over [`MAX_FILE_BYTES`], or a file the parser refuses.
    pub fn open(bytes: Vec<u8>) -> Result<Self, String> {
        if bytes.is_empty() {
            return Err("the file is empty".to_owned());
        }
        if bytes.len() > MAX_FILE_BYTES {
            return Err(format!(
                "the file is {} bytes, over the player's limit of {MAX_FILE_BYTES} bytes",
                bytes.len()
            ));
        }
        let deck = open_bytes_with(bytes, &Limits::default()).map_err(|e| e.to_string())?;
        let entries = keynote_render::used_entries(&deck).into_iter().collect();
        Ok(Self { deck, entries })
    }

    /// The parsed presentation.
    #[must_use]
    pub fn presentation(&self) -> &Presentation {
        &self.deck
    }

    /// Number of slides (skipped slides included).
    #[must_use]
    pub fn slide_count(&self) -> usize {
        self.deck.slides().len()
    }

    /// `{"generation","slides","skipped","masters","width","height","media"}` as JSON;
    /// width and height are `null` when the file stores no slide size.
    #[must_use]
    pub fn info_json(&self) -> String {
        let size = self.deck.slide_size();
        let mut json = JsonObject::new();
        json.string("generation", self.deck.generation().name())
            .count("slides", self.slide_count())
            .count("skipped", self.deck.slides().iter().filter(|s| s.skipped).count())
            .count("masters", self.deck.masters().len())
            .optional_number("width", size.map(|s| s.width))
            .optional_number("height", size.map(|s| s.height))
            .count("media", self.entries.len());
        json.finish()
    }

    /// The package entries the slides load (pictures, movies, posters, backgrounds,
    /// thumbnails), sorted: the order [`Self::page_html`] expects its URLs in.
    #[must_use]
    pub fn used_entries(&self) -> &[String] {
        &self.entries
    }

    /// The bytes of one entry from [`Self::used_entries`] (no other entry is handed out).
    ///
    /// # Errors
    /// An entry the slides do not use, or one the package cannot read within its limits.
    pub fn entry_bytes(&mut self, name: &str) -> Result<Vec<u8>, String> {
        if !self.entries.iter().any(|e| e == name) {
            return Err(format!("`{name}` is not a media entry of the slides"));
        }
        let bytes = self.deck.read_entry(name).map_err(|e| e.to_string())?;
        Ok(keynote_render::browser_bytes(name, bytes))
    }

    /// The whole player page (toolbar, slides, info and notes panes, `viewer.js`) with
    /// `urls[i]` as the URL of `used_entries()[i]` (see [`media_urls`]).
    #[must_use]
    pub fn page_html(&self, title: &str, urls: &[String]) -> String {
        let map = media_urls(&self.entries, urls);
        player_page(&self.deck, title, &|entry| resolve(&map, entry))
    }

    /// One slide's frame (index from 0; empty out of range), URLs as for [`Self::page_html`].
    #[must_use]
    pub fn slide_html(&self, index: usize, urls: &[String]) -> String {
        let map = media_urls(&self.entries, urls);
        keynote_render::slide_html(&self.deck, index, &|entry| resolve(&map, entry))
    }

    /// The deck as Markdown, pictures named by their entry in the package.
    #[must_use]
    pub fn markdown(&self, title: &str) -> String {
        keynote_render::deck_markdown(&self.deck, title, &str::to_owned)
    }
}

fn resolve(map: &BTreeMap<&str, &str>, entry: &str) -> String {
    map.get(entry).map_or(MISSING_MEDIA_URL, |url| url).to_owned()
}

/// Pairs entries with the URLs the page made for them, keeping only `blob:` URLs of plain
/// printable ASCII without quotes or angle brackets (what `URL.createObjectURL` returns);
/// anything else is dropped, so the slide shows [`MISSING_MEDIA_URL`] instead.
#[must_use]
pub fn media_urls<'a>(entries: &'a [String], urls: &'a [String]) -> BTreeMap<&'a str, &'a str> {
    entries
        .iter()
        .zip(urls)
        .filter(|(_, url)| blob_url(url))
        .map(|(entry, url)| (entry.as_str(), url.as_str()))
        .collect()
}

fn blob_url(url: &str) -> bool {
    url.len() <= 2048
        && url.starts_with("blob:")
        && url
            .bytes()
            .all(|b| (0x21..=0x7e).contains(&b) && !b"\"'<>\\`".contains(&b))
}

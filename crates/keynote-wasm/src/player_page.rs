//! The page the player shows a deck in: the same toolbar, panes and slide frames as
//! `kn serve`'s viewer, driven by the same `viewer.js` (copied next to the player's
//! `index.html` by scripts/build-web.sh). It has no file browser and no export dialog.
//! The player puts it in an `<iframe srcdoc>`, so every deck starts a fresh `viewer.js`.

use keynote::Presentation;
use keynote_render::{slides_html, STYLE, VIEWER_CSS};

/// The inner page's policy: scripts only from the player's own origin (`viewer.js`), media
/// only from `blob:` and `data:` URLs the player made, no network.
pub const PAGE_CSP: &str = "default-src 'none'; script-src 'self'; style-src 'unsafe-inline'; \
img-src blob: data:; media-src blob: data:; base-uri 'none'; form-action 'none'";

/// The toolbar buttons `viewer.js` wires up (`data-action`, `data-toggle`), in the same
/// order as `kn serve`, without its file browser and export buttons.
const BUTTONS: &str = "<button data-action=\"prev\" title=\"Previous (←)\">‹</button><span class=\"counter\"></span>\
<button data-action=\"next\" title=\"Next (→)\">›</button><button data-action=\"grid\" title=\"Grid (G)\">Grid</button>\
<button data-action=\"thumbs\" title=\"Keynote thumbnails (T)\">Thumbs</button>\
<button data-action=\"diff\" title=\"Diff with Keynote's thumbnail, then onion skin (D)\">Diff</button><button data-action=\"present\" title=\"Present (P)\">Present</button>\
<button data-toggle=\"skipped\" title=\"Show skipped slides (H)\">Skipped</button><button data-toggle=\"comments\" title=\"Comment markers (C)\">Comments</button>\
<button data-toggle=\"info\" title=\"Info (I)\">Info</button><button data-toggle=\"notes\" title=\"Notes (N)\">Notes</button>";

/// The page's own rules on top of the viewer's: no file-browser column.
const PLAYER_CSS: &str = "body.player{--files:0px}body.player .files-pane{display:none}";

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// The whole page for `deck`; `url` maps a media entry to its URL.
#[must_use]
pub fn player_page(deck: &Presentation, title: &str, url: &dyn Fn(&str) -> String) -> String {
    format!(
        "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\">\
<meta http-equiv=\"Content-Security-Policy\" content=\"{PAGE_CSP}\">\
<meta name=\"viewport\" content=\"width=device-width\"><title>{title}</title>\
<style>{STYLE}{VIEWER_CSS}{PLAYER_CSS}</style></head><body class=\"viewer view-slides player\">\
<header class=\"bar\"><span class=\"title\">{title}</span>{BUTTONS}</header>\
<main class=\"deck\"{show}>{slides}</main><aside class=\"info-pane\"></aside><footer class=\"notes-pane\"></footer>\
<script src=\"viewer.js\" defer></script></body></html>",
        title = escape(title),
        slides = slides_html(deck, url),
        show = keynote_render::deck_attributes(deck),
    )
}

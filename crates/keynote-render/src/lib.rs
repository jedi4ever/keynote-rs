//! Renders presentations read by [`keynote`].
//!
//! HTML first (ADR 0013): every slide is a box at the slide size in CSS pixels (one pixel
//! per point), its objects absolutely positioned at their frames. The browser wraps text,
//! so line breaks match Keynote's only where the fonts and widths agree.

mod entries;
mod escape;
mod export;
mod fonts;
mod html;
mod html_fill;
mod html_media;
mod html_meta;
mod html_paragraph;
mod html_shadow;
mod html_shape;
mod html_table;
mod html_text_box;
mod markdown;
mod media_page;

pub use entries::used_entries;
pub use export::{
    deck_html, deck_html_for, parse_slides, print_html, slides_html, slides_html_for, used_entries_for,
};
pub use html::{slide_html, STYLE};
pub use markdown::deck_markdown;
pub use media_page::media_page_html;

/// The viewer script: keyboard navigation, present mode, panes, playback. Serve it as
/// `viewer.js` next to [`deck_html`] pages.
pub const VIEWER_JS: &str = include_str!("viewer.js");

/// Styles for the viewer's toolbar, panes and present mode.
pub const VIEWER_CSS: &str = include_str!("viewer.css");

/// A file name for a package entry that is safe to write into a folder or put in a URL:
/// `Data/pic 1.png` -> `Data_pic_1.png`.
#[must_use]
pub fn safe_name(entry: &str) -> String {
    let name: String = entry
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') {
                c
            } else {
                '_'
            }
        })
        .collect();
    name.trim_start_matches('.').to_owned()
}

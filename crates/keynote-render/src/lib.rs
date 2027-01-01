//! Renders presentations read by [`keynote`].
//!
//! HTML first (ADR 0013): every slide is a box at the slide size in CSS pixels (one pixel
//! per point), its objects absolutely positioned at their frames. The browser wraps text,
//! so line breaks match Keynote's only where the fonts and widths agree.
//!
//! Two layers (ADR 0016). The high-level one is [`prelude`]: open a deck, then one method
//! per output ([`PresentationExt`]), options in [`ExportOptions`]:
//!
//! ```no_run
//! use keynote_render::prelude::*;
//!
//! let mut deck = open("talk.key")?;
//! std::fs::write("talk.md", deck.to_markdown())?;
//! deck.write_html_dir_with("talk-html", &ExportOptions::default().slides(1..=3))?;
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! The low-level layer is the functions those methods wrap ([`slide_html`],
//! [`deck_html_for`], [`print_html`], [`deck_markdown`], [`used_entries_for`], ...), for
//! callers that serve pages themselves and map media to their own URLs, as `kn serve` does.
//! The guide is `docs/library.md`.
#![warn(missing_docs)]

mod chart_3d;
mod chart_3d_paint;
mod chart_3d_shadow;
#[cfg(test)]
mod chart_3d_test;
mod chart_format;
mod chart_guides;
mod chart_plot;
mod chart_range;
mod chart_scale;
mod chart_svg;
mod chart_symbol;

mod animation_text;
mod browser_image;
mod browser_pdf;
mod browser_pdf_art;
mod browser_png;
mod css_color;
mod entries;
mod escape;
mod export;
mod export_options;
mod font_face;
mod font_kind;
mod fonts;
mod html;
mod html_char_effects;
#[cfg(test)]
mod html_char_effects_test;
mod html_chart;
mod html_chart_3d;
mod html_chart_3d_lines;
mod html_chart_3d_pie;
mod html_chart_bars;
mod html_chart_lines;
mod html_chart_paint;
mod html_chart_pie;
mod html_comment;
mod html_direction;

mod html_builds;
mod html_directions;
mod html_fill;
mod html_folder;
mod html_grown_box;
mod html_label;
mod html_line_end;
mod html_media;
mod html_meta;
mod html_paragraph;
mod html_paragraph_layout;
mod html_reflection;
mod html_run;
mod html_shadow;
mod html_shape;
mod html_show;
mod html_table;
mod html_table_controls;
mod html_table_edges;
mod html_table_lines;
mod html_table_text;
mod html_text_box;
mod label_stand_in;
mod markdown;
mod markdown_chart;
mod media_page;
mod presentation_ext;
mod single_file;

pub use browser_image::{browser_bytes, browser_mime};
pub use entries::used_entries;
pub use export::{
    deck_html, deck_html_for, parse_slides, print_html, slides_html, slides_html_for, used_entries_for,
};
pub use export_options::{ExportError, ExportOptions};
pub use html::{slide_html, STYLE};
pub use html_folder::{media_path, write_html_dir, HtmlFolder};
pub use html_show::deck_attributes;
/// The parser crate, so `keynote-render` is the only dependency a converting program needs.
pub use keynote;
pub use markdown::deck_markdown;
pub use media_page::media_page_html;
pub use presentation_ext::PresentationExt;
pub use single_file::{data_uri, single_file_html, SingleFile};

/// Everything a caller of the high-level layer needs: `use keynote_render::prelude::*;`.
pub mod prelude {
    pub use crate::{ExportError, ExportOptions, HtmlFolder, PresentationExt, SingleFile};
    pub use keynote::{
        open, open_bytes, open_bytes_with, open_with, Cell, CellValue, KeynoteError, Limits, Master, Media,
        MediaKind, Presentation, Slide, Table, TextBlock,
    };
}

/// The examples of `docs/library.md`, compiled and run by `cargo test --doc`.
#[cfg(doctest)]
#[doc = include_str!("../../../docs/library.md")]
pub struct LibraryGuideExamples;

/// The viewer script: keyboard navigation, present mode (with transitions and builds),
/// panes, playback. Serve it as `viewer.js` next to [`deck_html`] pages.
pub const VIEWER_JS: &str = concat!(
    include_str!("tabs.js"),
    include_str!("viewer_builds.js"),
    include_str!("viewer.js")
);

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

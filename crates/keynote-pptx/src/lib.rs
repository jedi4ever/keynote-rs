//! Maps a Keynote presentation read by the `keynote` crate to a PowerPoint presentation of
//! the `pptx-writer` crate (ADR 0049, `docs/pptx.md`).
//!
//! Level 1: static slides. Every object is placed directly on its slide in the slide's
//! drawing order, the master's objects under the slide's own; there are no PowerPoint
//! masters, layouts or placeholders. What a deck holds that the pptx cannot show (builds,
//! transitions, charts, ...) is counted in [`Conversion::left_out`], never dropped
//! silently.
//!
//! ```no_run
//! let mut deck = keynote::open("talk.key")?;
//! let all: Vec<usize> = (0..deck.slides().len()).collect();
//! let out = keynote_pptx::convert(&mut deck, &all);
//! std::fs::write("talk.pptx", out.presentation.to_bytes()?)?;
//! if let Some(line) = out.left_out.summary() {
//!     eprintln!("not carried over: {line}");
//! }
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
#![warn(missing_docs)]

mod background;
mod context;
mod font;
mod left_out;
mod movie;
mod paint;
mod paragraph;
mod picture;
mod run;
mod shadow;
mod shape;
mod slide;
mod table;
mod table_cell;
mod text_box;
mod text_height;
mod units;
mod winding;

pub use left_out::{LeftOut, Loss};

use context::Context;

/// Slides fall back to 1024 x 768 points when the deck stores no size.
const DEFAULT_SIZE: keynote::Size = keynote::Size {
    width: 1024.0,
    height: 768.0,
};

/// A converted deck: the presentation to write and what it leaves out.
#[derive(Debug)]
pub struct Conversion {
    /// The PowerPoint presentation.
    pub presentation: pptx_writer::Presentation,
    /// What the deck holds that the presentation does not show, counted.
    pub left_out: LeftOut,
}

/// Converts the slides at `slides` (indices into [`keynote::Presentation::slides`], in the
/// order given; out-of-range indices are ignored). Slides skipped in the show are kept,
/// marked hidden.
pub fn convert(deck: &mut keynote::Presentation, slides: &[usize]) -> Conversion {
    let size = deck.slide_size().unwrap_or(DEFAULT_SIZE);
    let list: Vec<keynote::Slide> = slides
        .iter()
        .filter_map(|&i| deck.slides().get(i).cloned())
        .collect();
    let masters = deck.masters().to_vec();
    let title = deck.name().map(str::to_owned);
    let mut read = |entry: &str| deck.read_entry(entry).ok();
    let mut cx = Context::new(&mut read, size);
    let mut presentation = pptx_writer::Presentation::new(units::emu(size.width), units::emu(size.height));
    presentation.title = title;
    for s in &list {
        let master = s.master.and_then(|m| masters.get(m));
        presentation.push(slide::slide(s, master, &mut cx));
    }
    let left_out = cx.left_out;
    Conversion {
        presentation,
        left_out,
    }
}

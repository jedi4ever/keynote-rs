//! Show settings and slide groups on the page (ADR 0044): `data-show` on the deck for the
//! viewer's present mode (type, loop, self-playing delays, restart when idle, play on open),
//! `data-depth` on indented frames, and rows for the info pane.

use std::fmt::Write;

use keynote::{Presentation, ShowSettings};

use crate::escape::escape;

fn json(show: &ShowSettings) -> String {
    let text = |v: Option<bool>| v.map(|v| v.to_string());
    let number = |v: Option<f64>| v.map(|v| v.to_string());
    let fields = [
        ("kind", show.kind.map(|k| format!("\"{}\"", k.name()))),
        ("loop", text(show.looping)),
        ("slide", number(show.slide_delay)),
        ("build", number(show.build_delay)),
        ("restart", text(show.idle_restart)),
        ("idle", number(show.idle_delay)),
        ("autoplay", text(show.auto_play)),
    ];
    let fields: Vec<String> = fields
        .into_iter()
        .filter_map(|(name, value)| Some(format!("\"{name}\":{}", value?)))
        .collect();
    format!("{{{}}}", fields.join(","))
}

/// ` data-show="{…}"` for the deck element, empty when the deck stores no settings.
#[must_use]
pub fn deck_attributes(deck: &Presentation) -> String {
    let show = deck.show();
    let decoded = ShowSettings {
        unread: Vec::new(),
        ..show.clone()
    };
    if decoded.is_empty() {
        return String::new();
    }
    format!(" data-show=\"{}\"", escape(&json(show)))
}

/// ` data-depth="N"` for an indented slide's frame.
pub(crate) fn depth_attribute(depth: u32) -> String {
    if depth == 0 {
        String::new()
    } else {
        format!(" data-depth=\"{depth}\"")
    }
}

/// `--depth:N;` for an indented slide's frame.
pub(crate) fn depth_style(depth: u32) -> String {
    if depth == 0 {
        String::new()
    } else {
        format!("--depth:{depth};")
    }
}

/// Info-pane rows: the slide's outline level, then the deck's show settings and facts.
pub(crate) fn meta_rows(deck: &Presentation, index: usize, out: &mut String) {
    let slides = deck.slides();
    if let Some(depth) = slides.get(index).map(|s| s.depth).filter(|d| *d > 0) {
        let parent = slides[..index].iter().rposition(|s| s.depth < depth);
        let _ = match parent {
            Some(p) => write!(
                out,
                "<dt>Outline level</dt><dd>{depth} (in the group of slide {})</dd>",
                p + 1
            ),
            None => write!(out, "<dt>Outline level</dt><dd>{depth}</dd>"),
        };
    }
    let show = deck.show();
    let yes_no = |v: bool| if v { "yes" } else { "no" };
    if let Some(kind) = show.kind {
        let _ = write!(out, "<dt>Show type</dt><dd>{}</dd>", kind.name());
    }
    if let Some(looping) = show.looping {
        let _ = write!(out, "<dt>Loop</dt><dd>{}</dd>", yes_no(looping));
    }
    match (show.slide_delay, show.build_delay) {
        (Some(slide), Some(build)) => {
            let _ = write!(
                out,
                "<dt>Self-playing delays</dt><dd>{slide} s per slide, {build} s per build</dd>"
            );
        }
        (Some(slide), None) => {
            let _ = write!(out, "<dt>Self-playing delays</dt><dd>{slide} s per slide</dd>");
        }
        (None, Some(build)) => {
            let _ = write!(out, "<dt>Self-playing delays</dt><dd>{build} s per build</dd>");
        }
        (None, None) => {}
    }
    match (show.idle_restart, show.idle_delay) {
        (Some(false), _) => out.push_str("<dt>Restart when idle</dt><dd>no</dd>"),
        (Some(true) | None, Some(delay)) => {
            let _ = write!(out, "<dt>Restart when idle</dt><dd>after {delay} s</dd>");
        }
        (Some(true), None) => out.push_str("<dt>Restart when idle</dt><dd>yes</dd>"),
        (None, None) => {}
    }
    if let Some(auto) = show.auto_play {
        let _ = write!(out, "<dt>Play on open</dt><dd>{}</dd>", yes_no(auto));
    }
    let facts = deck.facts();
    let rows = [
        ("Format version", facts.format_version.as_deref()),
        ("Saved by", facts.build_history.last().map(String::as_str)),
        ("Application", facts.application.as_deref()),
        ("Time stamp", facts.time_stamp.as_deref()),
        ("Language", facts.language.as_deref()),
    ];
    for (label, value) in rows {
        if let Some(value) = value {
            let _ = write!(out, "<dt>{label}</dt><dd>{}</dd>", escape(value));
        }
    }
}

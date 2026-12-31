//! The `kn info` lines for the show settings, slide groups and document facts (ADR 0044).

use std::io::{self, Write};

use keynote::Presentation;

/// `5` for 5.0, `2.5` for 2.5.
pub(crate) fn seconds(value: f64) -> String {
    format!("{value}")
}

fn yes_no(value: bool) -> &'static str {
    if value {
        "yes"
    } else {
        "no"
    }
}

pub(crate) fn write(deck: &Presentation, out: &mut dyn Write) -> io::Result<()> {
    if let Some(size) = deck.slide_size() {
        writeln!(out, "slide size: {} x {} pt", size.width, size.height)?;
    }
    let facts = deck.facts();
    let text = [
        ("format version", &facts.format_version),
        ("application", &facts.application),
        ("time stamp", &facts.time_stamp),
        ("language", &facts.language),
        ("locale", &facts.locale),
    ];
    for (label, value) in text {
        if let Some(value) = value {
            writeln!(out, "{label}: {value}")?;
        }
    }
    if !facts.build_history.is_empty() {
        writeln!(out, "build history: {}", facts.build_history.join(", "))?;
    }
    let show = deck.show();
    if let Some(kind) = show.kind {
        writeln!(out, "show type: {}", kind.name())?;
    }
    if let Some(looping) = show.looping {
        writeln!(out, "loop: {}", yes_no(looping))?;
    }
    if let Some(delay) = show.slide_delay {
        writeln!(out, "self-playing slide delay: {} s", seconds(delay))?;
    }
    if let Some(delay) = show.build_delay {
        writeln!(out, "self-playing build delay: {} s", seconds(delay))?;
    }
    if let Some(restart) = show.idle_restart {
        writeln!(out, "restart when idle: {}", yes_no(restart))?;
    }
    if let Some(delay) = show.idle_delay {
        writeln!(out, "idle time before restart: {} s", seconds(delay))?;
    }
    if let Some(auto) = show.auto_play {
        writeln!(out, "play on open: {}", yes_no(auto))?;
    }
    for (place, value) in &show.unread {
        writeln!(out, "show setting not decoded: {place} = {value}")?;
    }
    let indented = deck.slides().iter().filter(|s| s.depth > 0).count();
    if indented > 0 {
        let deepest = deck.slides().iter().map(|s| s.depth).max().unwrap_or(0);
        writeln!(out, "indented slides: {indented} (deepest level {deepest})")?;
    }
    Ok(())
}

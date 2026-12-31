//! A deck as Markdown: per slide its text, tables, pictures and movies, notes and comments.

use std::fmt::Write;

use keynote::{Cell, MediaKind, Presentation, Table};

/// Text safe at the start of a Markdown line (no accidental headings, lists or quotes).
fn line(text: &str) -> String {
    let trimmed = text.trim_end();
    match trimmed.chars().next() {
        Some('#' | '>' | '-' | '+' | '*' | '|') => format!("\\{trimmed}"),
        _ => trimmed.to_owned(),
    }
}

fn cell(cell: &Cell) -> String {
    cell.shown_text().replace('|', "\\|").replace('\n', "<br>")
}

fn table_markdown(table: &Table, out: &mut String) {
    for (index, row) in table.cells.chunks(table.columns.max(1)).enumerate() {
        let cells: Vec<String> = row.iter().map(cell).collect();
        let _ = writeln!(out, "| {} |", cells.join(" | "));
        if index == 0 {
            let _ = writeln!(out, "|{}", " --- |".repeat(row.len()));
        }
    }
    out.push('\n');
}

fn file_name(entry: &str) -> &str {
    entry.rsplit('/').next().unwrap_or(entry)
}

/// The deck as Markdown; `url` maps a picture or movie entry to its link.
#[must_use]
pub fn deck_markdown(deck: &Presentation, title: &str, url: &dyn Fn(&str) -> String) -> String {
    let mut out = format!("# {}\n\n", line(title));
    for (index, slide) in deck.slides().iter().enumerate() {
        let skipped = if slide.skipped { " (skipped)" } else { "" };
        let _ = writeln!(out, "## Slide {}{skipped}\n", index + 1);
        for block in &slide.text {
            for paragraph in block.paragraphs.iter().filter(|p| !p.trim().is_empty()) {
                let _ = writeln!(out, "{}  ", line(paragraph));
            }
            out.push('\n');
        }
        if let Some(note) = crate::animation_text::markdown_note(slide) {
            let _ = writeln!(out, "{note}\n");
        }
        for table in &slide.tables {
            table_markdown(table, &mut out);
        }
        for chart in &slide.charts {
            crate::markdown_chart::chart_markdown(chart, &mut out);
        }
        for media in &slide.media {
            match (media.kind, &media.entry) {
                (MediaKind::Image, Some(entry)) => {
                    let _ = writeln!(out, "![{}]({})\n", file_name(entry), url(entry));
                }
                (MediaKind::Movie, Some(entry)) => {
                    let _ = writeln!(out, "[Movie: {}]({})\n", file_name(entry), url(entry));
                }
                (MediaKind::Movie, None) => out.push_str("Movie (linked, not stored in the file)\n\n"),
                (MediaKind::Image, None) => {}
            }
        }
        if !slide.notes.is_empty() {
            out.push_str("Notes:\n\n");
            for paragraph in &slide.notes {
                let _ = writeln!(out, "> {}  ", paragraph.trim_end());
            }
            out.push('\n');
        }
        comments_markdown(&slide.comments, &mut out);
    }
    out
}

/// Each comment as a quote, its heading (author, time, what it is on) in bold first.
fn comments_markdown(comments: &[keynote::Comment], out: &mut String) {
    if comments.is_empty() {
        return;
    }
    out.push_str("Comments:\n\n");
    for comment in comments {
        let heading = comment.heading();
        if heading.is_empty() && comment.paragraphs.is_empty() {
            continue;
        }
        if !heading.is_empty() {
            let _ = writeln!(out, "> **{heading}:**  ");
        }
        for paragraph in &comment.paragraphs {
            let _ = writeln!(out, "> {}  ", paragraph.trim_end());
        }
        out.push('\n');
    }
}

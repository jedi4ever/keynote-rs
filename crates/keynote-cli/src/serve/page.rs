//! The viewer page: toolbar, file tree, slides, info and notes panes.

use std::collections::BTreeMap;
use std::fmt::Write;

use keynote::Presentation;
use keynote_render::{media_page_html, slides_html, STYLE, VIEWER_CSS};

use super::http::encode;

pub(crate) fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Folder name -> (sub-folders, deck file names).
#[derive(Default)]
struct Folder {
    folders: BTreeMap<String, Folder>,
    decks: Vec<(String, String)>,
}

fn tree(names: &[String]) -> Folder {
    let mut root = Folder::default();
    for name in names {
        let parts: Vec<&str> = name.split('/').collect();
        let (file, dirs) = parts.split_last().unwrap_or((&"", &[]));
        let folder = dirs
            .iter()
            .fold(&mut root, |f, d| f.folders.entry((*d).to_owned()).or_default());
        folder.decks.push(((*file).to_owned(), name.clone()));
    }
    root
}

fn tree_html(folder: &Folder, current: Option<&str>, out: &mut String) {
    out.push_str("<ul>");
    for (name, sub) in &folder.folders {
        let open = current.is_some_and(|c| contains(sub, c));
        let _ = write!(
            out,
            "<li><details{}><summary>{}</summary>",
            if open { " open" } else { "" },
            escape(name)
        );
        tree_html(sub, current, out);
        out.push_str("</details></li>");
    }
    for (file, path) in &folder.decks {
        let here = if current == Some(path.as_str()) {
            " class=\"here\""
        } else {
            ""
        };
        let label = file.strip_suffix(".key").unwrap_or(file);
        let _ = write!(
            out,
            "<li{here} data-path=\"{}\"><a href=\"/deck/{}\" title=\"{}\">{}</a></li>",
            escape(path),
            encode(path),
            escape(path),
            escape(label)
        );
    }
    out.push_str("</ul>");
}

fn contains(folder: &Folder, path: &str) -> bool {
    folder.decks.iter().any(|(_, p)| p == path) || folder.folders.values().any(|f| contains(f, path))
}

/// What a deck page shows.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum View {
    Slides,
    Media,
    Markdown,
}

impl View {
    pub(crate) fn parse(name: Option<&str>) -> Self {
        match name {
            Some("media") => Self::Media,
            Some("markdown") => Self::Markdown,
            _ => Self::Slides,
        }
    }
}

const SLIDE_BUTTONS: &str = "<button data-action=\"prev\" title=\"Previous (←)\">‹</button><span class=\"counter\"></span>\
<button data-action=\"next\" title=\"Next (→)\">›</button><button data-action=\"grid\" title=\"Grid (G)\">Grid</button>\
<button data-action=\"thumbs\" title=\"Keynote thumbnails (T)\">Thumbs</button>\
<button data-action=\"diff\" title=\"Diff with Keynote's thumbnail, then onion skin (D)\">Diff</button><button data-action=\"present\" title=\"Present (P)\">Present</button>\
<button data-toggle=\"skipped\" title=\"Show skipped slides (H)\">Skipped</button><button data-toggle=\"comments\" title=\"Comment markers (C)\">Comments</button>\
<button data-action=\"export\" title=\"Export slides as HTML or PDF (X)\">Export</button>";

fn views_html(encoded: &str, view: View) -> String {
    let tab = |v: View, query: &str, label: &str| {
        let on = if v == view { " class=\"on\"" } else { "" };
        format!("<a{on} href=\"/deck/{encoded}{query}\">{label}</a>")
    };
    format!(
        "<span class=\"views\">{}{}{}</span>",
        tab(View::Slides, "", "Slides"),
        tab(View::Media, "?view=media", "Media"),
        tab(View::Markdown, "?view=markdown", "Markdown")
    )
}

/// The whole page; `deck` is the open deck and its path, if any.
pub(crate) fn page(
    names: &[String],
    deck: Option<(&str, &Presentation)>,
    view: View,
    source: bool,
) -> String {
    let current = deck.map(|(path, _)| path);
    let title = current.unwrap_or("Keynote decks");
    let mut out = format!(
        "<!doctype html><html><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width\">\
<title>{}</title><style>{STYLE}{VIEWER_CSS}</style></head><body class=\"viewer {}\">\
<header class=\"bar\"><button data-toggle=\"files\" title=\"File browser (B)\">Files</button>\
<span class=\"title\">{}</span>",
        escape(title),
        match view {
            View::Slides => "view-slides",
            View::Media => "view-media",
            View::Markdown => "view-markdown",
        },
        escape(title)
    );
    if let Some((path, _)) = deck {
        out.push_str(&views_html(&encode(path), view));
        if view == View::Slides {
            out.push_str(SLIDE_BUTTONS);
            out.push_str("<button data-toggle=\"info\" title=\"Info (I)\">Info</button><button data-toggle=\"notes\" title=\"Notes (N)\">Notes</button>");
        }
    }
    let _ = write!(
        out,
        "</header><aside class=\"files-pane\"><input type=\"search\" placeholder=\"Filter {} decks\">",
        names.len()
    );
    tree_html(&tree(names), current, &mut out);
    out.push_str("</aside><main class=\"deck\"");
    if let (Some((_, deck)), View::Slides) = (deck, view) {
        out.push_str(&keynote_render::deck_attributes(deck));
    }
    out.push('>');
    match deck {
        Some((path, deck)) => {
            let encoded = encode(path);
            let url = |entry: &str| format!("/media/{encoded}?e={}", encode(entry));
            match view {
                View::Slides => out.push_str(&slides_html(deck, &url)),
                View::Media => {
                    out.push_str(&media_page_html(deck, &url, &|n| format!("/deck/{encoded}#{n}")));
                }
                View::Markdown => out.push_str(&super::markdown::markdown_view(deck, path, &encoded, source)),
            }
        }
        None => out.push_str(
            "<p style=\"text-align:center;color:#aaa;margin-top:30vh\">Pick a deck on the left.</p>\
<p class=\"keys\" style=\"text-align:center;color:#888;font-size:13px\">Keys: ← → move, P present, G grid, \
B / I / N panes, H skipped slides, T Keynote's thumbnail, D diff with it (again: onion skin), X export</p>",
        ),
    }
    out.push_str(
        "</main><aside class=\"info-pane\"></aside><footer class=\"notes-pane\"></footer>\
<script src=\"/assets/viewer.js\" defer></script></body></html>",
    );
    out
}

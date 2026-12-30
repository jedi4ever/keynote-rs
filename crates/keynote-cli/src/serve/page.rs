//! The viewer page: toolbar, file tree, slides, info and notes panes.

use std::collections::BTreeMap;
use std::fmt::Write;

use keynote::Presentation;
use keynote_render::{slides_html, STYLE, VIEWER_CSS};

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

/// The whole page; `deck` is the open deck and its path, if any.
pub(crate) fn page(names: &[String], deck: Option<(&str, &Presentation)>) -> String {
    let current = deck.map(|(path, _)| path);
    let title = current.unwrap_or("Keynote decks");
    let mut out = format!(
        "<!doctype html><html><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width\">\
<title>{}</title><style>{STYLE}{VIEWER_CSS}</style></head><body class=\"viewer\">\
<header class=\"bar\"><button data-toggle=\"files\" title=\"File browser (B)\">Files</button>\
<span class=\"title\">{}</span>",
        escape(title),
        escape(title)
    );
    if deck.is_some() {
        out.push_str(
            "<button data-action=\"prev\" title=\"Previous (←)\">‹</button><span class=\"counter\"></span>\
<button data-action=\"next\" title=\"Next (→)\">›</button><button data-action=\"grid\" title=\"Grid (G)\">Grid</button><button data-action=\"thumbs\" title=\"Keynote thumbnails (T)\">Thumbs</button><button data-action=\"present\" title=\"Present (P)\">Present</button>\
<button data-toggle=\"skipped\" title=\"Show skipped slides (H)\">Skipped</button><button data-toggle=\"info\" title=\"Info (I)\">Info</button><button data-toggle=\"notes\" title=\"Notes (N)\">Notes</button>",
        );
    }
    let _ = write!(
        out,
        "</header><aside class=\"files-pane\"><input type=\"search\" placeholder=\"Filter {} decks\">",
        names.len()
    );
    tree_html(&tree(names), current, &mut out);
    out.push_str("</aside><main class=\"deck\">");
    match deck {
        Some((path, deck)) => {
            let encoded = encode(path);
            out.push_str(&slides_html(deck, &|entry| {
                format!("/media/{encoded}?e={}", encode(entry))
            }));
        }
        None => out.push_str(
            "<p style=\"text-align:center;color:#aaa;margin-top:30vh\">Pick a deck on the left.</p>",
        ),
    }
    out.push_str(
        "</main><aside class=\"info-pane\"></aside><footer class=\"notes-pane\"></footer>\
<script src=\"/assets/viewer.js\" defer></script></body></html>",
    );
    out
}

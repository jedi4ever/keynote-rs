//! Per-deck routes: the viewer page and its views, print pages, zip export, media.

use std::io;
use std::net::TcpStream;

use keynote::Presentation;
use keynote_render::{deck_markdown, parse_slides, print_html, used_entries};

use super::decks::Decks;
use super::http::{decode, encode, respond, respond_download, respond_ranged, Request};
use super::page::{self, View};

const HTML: &str = "text/html; charset=utf-8";

pub(super) fn not_found(stream: &mut TcpStream) -> io::Result<()> {
    respond(stream, "404 Not Found", "text/plain", b"not found")
}

fn bad_request(stream: &mut TcpStream, message: &str) -> io::Result<()> {
    respond(
        stream,
        "400 Bad Request",
        "text/plain; charset=utf-8",
        message.as_bytes(),
    )
}

/// The decoded value of `name` in a query string.
fn query_value(query: Option<&str>, name: &str) -> Option<String> {
    query?.split('&').find_map(|pair| {
        let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
        (key == name).then(|| decode(value)).flatten()
    })
}

fn file_stem(relative: &str) -> String {
    relative
        .rsplit('/')
        .next()
        .unwrap_or("deck")
        .trim_end_matches(".key")
        .to_owned()
}

fn media_url(relative: &str) -> impl Fn(&str) -> String {
    let encoded = encode(relative);
    move |entry| format!("/media/{encoded}?e={}", encode(entry))
}

fn selection(deck: &Presentation, request: &Request) -> Result<Vec<usize>, String> {
    parse_slides(
        &query_value(request.query.as_deref(), "slides").unwrap_or_default(),
        deck.slides().len(),
    )
}

/// `/deck/PATH`: the viewer (`?view=media|markdown`), a print page (`?view=print&slides=`)
/// or the Markdown file (`?view=markdown&download=1`).
pub(super) fn deck(
    stream: &mut TcpStream,
    decks: &Decks,
    relative: &str,
    request: &Request,
) -> io::Result<()> {
    let Some(deck) = decks.open(relative) else {
        return not_found(stream);
    };
    let Ok(deck) = deck.lock() else {
        return not_found(stream);
    };
    let query = request.query.as_deref();
    let view_name = query_value(query, "view");
    let url = media_url(relative);
    if view_name.as_deref() == Some("print") {
        return match selection(&deck, request) {
            Ok(indices) => respond(
                stream,
                "200 OK",
                HTML,
                print_html(&deck, relative, &indices, &url, Some("/assets/viewer.js")).as_bytes(),
            ),
            Err(message) => bad_request(stream, &message),
        };
    }
    let view = View::parse(view_name.as_deref());
    if view == View::Markdown && query_value(query, "download").is_some() {
        let markdown = deck_markdown(&deck, relative, &url);
        let name = format!("{}.md", file_stem(relative));
        return respond_download(stream, "text/markdown; charset=utf-8", &name, markdown.as_bytes());
    }
    let source = query_value(query, "mode").as_deref() == Some("source");
    let html = page::page(&decks.list(), Some((relative, &deck)), view, source);
    respond(stream, "200 OK", HTML, html.as_bytes())
}

/// `/export/PATH?slides=LIST`: the chosen slides as an HTML zip with their media.
pub(super) fn export(
    stream: &mut TcpStream,
    decks: &Decks,
    relative: &str,
    request: &Request,
) -> io::Result<()> {
    let Some(deck) = decks.open(relative) else {
        return not_found(stream);
    };
    let Ok(mut deck) = deck.lock() else {
        return not_found(stream);
    };
    let indices = match selection(&deck, request) {
        Ok(indices) => indices,
        Err(message) => return bad_request(stream, &message),
    };
    let name = file_stem(relative);
    match crate::export_zip::export_zip(&mut deck, &name, &indices) {
        Ok(bytes) => respond_download(stream, "application/zip", &format!("{name}.zip"), &bytes),
        Err(_) => respond(
            stream,
            "500 Internal Server Error",
            "text/plain",
            b"export failed",
        ),
    }
}

/// `/media/PATH?e=ENTRY`: a picture or movie the rendered deck uses, with byte ranges.
pub(super) fn media(
    stream: &mut TcpStream,
    decks: &Decks,
    relative: &str,
    request: &Request,
) -> io::Result<()> {
    let Some(entry) = query_value(request.query.as_deref(), "e") else {
        return not_found(stream);
    };
    let bytes = (|| {
        let deck = decks.open(relative)?;
        let mut deck = deck.lock().ok()?;
        if !used_entries(&deck).contains(&entry) {
            return None;
        }
        let bytes = deck.read_entry(&entry).ok()?;
        Some(keynote_render::browser_bytes(&entry, bytes))
    })();
    match bytes {
        Some(bytes) => respond_ranged(
            stream,
            keynote_render::browser_mime(&entry, &bytes),
            &bytes,
            request.range.as_deref(),
        ),
        None => not_found(stream),
    }
}

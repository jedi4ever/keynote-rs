//! `kn serve DIR`: a read-only viewer for the decks under DIR.
//!
//! Routes: `/` the file browser; `/deck/PATH` deck PATH (relative to DIR; the slide is in
//! the URL fragment, `#12`); `/media/PATH?e=ENTRY` a picture or movie of that deck, only
//! when the rendered page uses ENTRY; `/assets/viewer.js` the viewer script.

mod decks;
mod http;
mod page;

use std::io::Write;
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use keynote::mime_type;

use crate::Failure;
use decks::Decks;
use http::{decode, read_request, respond, respond_ranged};
use keynote_render::used_entries;

const MAX_CONNECTIONS: usize = 16;
const HTML: &str = "text/html; charset=utf-8";

pub(crate) fn run(args: &[String], out: &mut dyn Write) -> Result<(), Failure> {
    let mut dir = None;
    let mut addr = "127.0.0.1:8650".to_owned();
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "--addr" => {
                rest.next()
                    .ok_or_else(|| Failure::Usage("`--addr` needs HOST:PORT".into()))?
                    .clone_into(&mut addr);
            }
            flag if flag.starts_with('-') => return Err(Failure::Usage(format!("unknown option `{flag}`"))),
            d if dir.is_none() => dir = Some(PathBuf::from(d)),
            _ => return Err(Failure::Usage("`kn serve` takes one DIR".into())),
        }
    }
    let dir = dir.ok_or_else(|| Failure::Usage("`kn serve` needs a DIR".into()))?;
    let decks = Arc::new(Decks::new(dir));
    let listener = TcpListener::bind(&addr)?;
    writeln!(out, "serving {} decks on http://{addr}/", decks.list().len())?;
    out.flush()?;
    let active = Arc::new(AtomicUsize::new(0));
    for stream in listener.incoming().flatten() {
        if active.load(Ordering::SeqCst) >= MAX_CONNECTIONS {
            continue;
        }
        active.fetch_add(1, Ordering::SeqCst);
        let (decks, active) = (Arc::clone(&decks), Arc::clone(&active));
        std::thread::spawn(move || {
            let _ = handle(stream, &decks);
            active.fetch_sub(1, Ordering::SeqCst);
        });
    }
    Ok(())
}

fn handle(mut stream: TcpStream, decks: &Decks) -> std::io::Result<()> {
    let Some(request) = read_request(&stream) else {
        return respond(&mut stream, "400 Bad Request", "text/plain", b"bad request");
    };
    let not_found = |stream: &mut TcpStream| respond(stream, "404 Not Found", "text/plain", b"not found");
    let path = request.path.as_str();
    if path == "/" {
        return respond(
            &mut stream,
            "200 OK",
            HTML,
            page::page(&decks.list(), None, page::View::Slides).as_bytes(),
        );
    }
    if path == "/assets/viewer.js" {
        return respond(
            &mut stream,
            "200 OK",
            "text/javascript; charset=utf-8",
            keynote_render::VIEWER_JS.as_bytes(),
        );
    }
    if let Some(relative) = path.strip_prefix("/deck/").and_then(decode) {
        let Some(deck) = decks.open(&relative) else {
            return not_found(&mut stream);
        };
        let Ok(deck) = deck.lock() else {
            return not_found(&mut stream);
        };
        let view = page::View::parse(query_value(request.query.as_deref(), "view").as_deref());
        if view == page::View::Markdown && query_value(request.query.as_deref(), "download").is_some() {
            let encoded = http::encode(&relative);
            let markdown = keynote_render::deck_markdown(&deck, &relative, &|entry| {
                format!("/media/{encoded}?e={}", http::encode(entry))
            });
            let name = relative
                .rsplit('/')
                .next()
                .unwrap_or("deck")
                .trim_end_matches(".key");
            return http::respond_download(
                &mut stream,
                "text/markdown; charset=utf-8",
                &format!("{name}.md"),
                markdown.as_bytes(),
            );
        }
        let html = page::page(&decks.list(), Some((&relative, &deck)), view);
        return respond(&mut stream, "200 OK", HTML, html.as_bytes());
    }
    if let Some(relative) = path.strip_prefix("/media/").and_then(decode) {
        let entry = request
            .query
            .as_deref()
            .and_then(|q| q.strip_prefix("e="))
            .and_then(decode);
        let bytes = entry.as_deref().and_then(|entry| {
            let deck = decks.open(&relative)?;
            let mut deck = deck.lock().ok()?;
            if !used_entries(&deck).contains(entry) {
                return None;
            }
            deck.read_entry(entry).ok()
        });
        return match (bytes, entry) {
            (Some(bytes), Some(entry)) => {
                respond_ranged(&mut stream, mime_type(&entry), &bytes, request.range.as_deref())
            }
            _ => not_found(&mut stream),
        };
    }
    not_found(&mut stream)
}

/// The decoded value of `name` in a query string.
fn query_value(query: Option<&str>, name: &str) -> Option<String> {
    query?.split('&').find_map(|pair| {
        let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
        (key == name).then(|| decode(value)).flatten()
    })
}

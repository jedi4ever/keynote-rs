//! `kn serve DIR`: a read-only viewer for the decks under DIR.
//!
//! Routes: `/` lists the decks; `/deck/N` renders deck N; `/deck/N/media?e=ENTRY` serves a
//! picture or movie of deck N, only when ENTRY is one the deck's slides use.

mod decks;
mod http;

use std::fmt::Write as _;
use std::io::Write;
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use keynote::mime_type;
use keynote_render::deck_html;

use crate::Failure;
use decks::Decks;
use http::{decode, encode, read_request, respond, respond_ranged};

const MAX_CONNECTIONS: usize = 16;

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
    let parts: Vec<&str> = request.path.trim_matches('/').split('/').collect();
    match parts.as_slice() {
        [""] => respond(
            &mut stream,
            "200 OK",
            "text/html; charset=utf-8",
            index(decks).as_bytes(),
        ),
        ["deck", n] => match n.parse().ok().and_then(|n| page(decks, n)) {
            Some(html) => respond(&mut stream, "200 OK", "text/html; charset=utf-8", html.as_bytes()),
            None => respond(&mut stream, "404 Not Found", "text/plain", b"no such deck"),
        },
        ["deck", n, "media"] => {
            let entry = request
                .query
                .as_deref()
                .and_then(|q| q.strip_prefix("e="))
                .and_then(decode);
            match (n.parse().ok(), entry) {
                (Some(n), Some(entry)) => match media(decks, n, &entry) {
                    Some(bytes) => {
                        respond_ranged(&mut stream, mime_type(&entry), &bytes, request.range.as_deref())
                    }
                    None => respond(&mut stream, "404 Not Found", "text/plain", b"no such media"),
                },
                _ => respond(&mut stream, "404 Not Found", "text/plain", b"no such media"),
            }
        }
        _ => respond(&mut stream, "404 Not Found", "text/plain", b"not found"),
    }
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn index(decks: &Decks) -> String {
    let mut html = String::from(
        "<!doctype html><meta charset=\"utf-8\"><title>Keynote decks</title>\
<style>body{font-family:sans-serif;margin:2em}li{margin:.3em 0}</style><h1>Keynote decks</h1><ol>",
    );
    for (i, path) in decks.list().iter().enumerate() {
        let _ = write!(
            html,
            "<li><a href=\"/deck/{}\">{}</a></li>",
            i + 1,
            escape(&decks.relative(path))
        );
    }
    html.push_str("</ol>");
    html
}

fn page(decks: &Decks, number: usize) -> Option<String> {
    let deck = decks.open(number)?;
    let deck = deck.lock().ok()?;
    let title = format!("Deck {number}");
    Some(deck_html(&deck, &title, &|entry| {
        format!("/deck/{number}/media?e={}", encode(entry))
    }))
}

fn media(decks: &Decks, number: usize, entry: &str) -> Option<Vec<u8>> {
    let deck = decks.open(number)?;
    let mut deck = deck.lock().ok()?;
    let used = deck
        .slides()
        .iter()
        .flat_map(|s| s.media.iter())
        .any(|m| m.entry.as_deref() == Some(entry) || m.poster.as_deref() == Some(entry));
    if !used {
        return None;
    }
    deck.read_entry(entry).ok()
}

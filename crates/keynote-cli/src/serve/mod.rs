//! `kn serve DIR`: a read-only viewer for the decks under DIR.
//!
//! Routes: `/` the file browser; `/deck/PATH` deck PATH (relative to DIR; the slide is in
//! the URL fragment, `#12`); `/media/PATH?e=ENTRY` a picture or movie of that deck, only
//! when the rendered page uses ENTRY; `/assets/viewer.js` the viewer script.

mod decks;
mod http;
mod markdown;
mod page;
mod routes;

use std::io::Write;
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use crate::Failure;
use decks::Decks;
use http::{decode, read_request, respond};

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
    // The bound address, so `--addr 127.0.0.1:0` reports the port the system picked.
    let bound = listener.local_addr()?;
    writeln!(out, "serving {} decks on http://{bound}/", decks.list().len())?;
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
    let path = request.path.as_str();
    if path == "/" {
        let html = page::page(&decks.list(), None, page::View::Slides, false);
        return respond(&mut stream, "200 OK", HTML, html.as_bytes());
    }
    if path == "/assets/viewer.js" {
        return respond(
            &mut stream,
            "200 OK",
            "text/javascript; charset=utf-8",
            keynote_render::VIEWER_JS.as_bytes(),
        );
    }
    let routes: [(&str, Route); 3] = [
        ("/deck/", routes::deck),
        ("/export/", routes::export),
        ("/media/", routes::media),
    ];
    for (prefix, route) in routes {
        if let Some(relative) = path.strip_prefix(prefix).and_then(decode) {
            return route(&mut stream, decks, &relative, &request);
        }
    }
    routes::not_found(&mut stream)
}

type Route = fn(&mut TcpStream, &Decks, &str, &http::Request) -> std::io::Result<()>;

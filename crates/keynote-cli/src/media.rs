//! `kn media`: list the pictures and movies on the slides, or write them to a folder.

use std::collections::BTreeSet;
use std::io::Write;
use std::path::{Path, PathBuf};

use keynote::{mime_type, MediaKind};
use keynote_render::prelude::ExportOptions;

use crate::Failure;

/// Without `-o`: one line per picture or movie (`SLIDE KIND MIME BYTES ENTRY`, tabs between).
/// With `-o DIR`: writes each stored file once, under its own name.
pub(crate) fn run(args: &[String], out: &mut dyn Write) -> Result<(), Failure> {
    let (mut dir, mut path, mut png) = (None, None, false);
    let mut options = ExportOptions::default();
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "-o" | "--output" => {
                let value = rest
                    .next()
                    .ok_or_else(|| Failure::Usage("`-o` needs a DIR".into()))?;
                dir = Some(PathBuf::from(value));
            }
            "--slides" => {
                let list = rest
                    .next()
                    .ok_or_else(|| Failure::Usage("`--slides` needs a list like 1-3,7".into()))?;
                options = options.slide_list(list);
            }
            "--png" => png = true,
            flag if flag.starts_with('-') => return Err(Failure::Usage(format!("unknown option `{flag}`"))),
            file if path.is_none() => path = Some(Path::new(file)),
            _ => return Err(Failure::Usage("`kn media` takes one FILE".into())),
        }
    }
    let path = path.ok_or_else(|| Failure::Usage("`kn media` needs a FILE".into()))?;
    let mut deck = crate::open(path)?;
    let indices = options
        .indices(&deck)
        .map_err(|e| Failure::Usage(e.to_string()))?;
    // (slide from 1, kind, entry) for every stored picture, movie and sound, in slide order.
    let mut items = Vec::new();
    for &index in &indices {
        for media in &deck.slides()[index].media {
            let Some(entry) = media.playable().map(str::to_owned) else {
                continue;
            };
            // The stored data decides: a sound sits in a picture or movie object.
            let kind = match (mime_type(&entry).split('/').next(), media.kind) {
                (Some("audio"), _) => "sound",
                (Some("video"), _) | (_, MediaKind::Movie) => "movie",
                (_, MediaKind::Image) => "picture",
            };
            items.push((index + 1, kind, entry));
        }
    }
    let Some(dir) = dir else {
        for (slide, kind, entry) in &items {
            let size = deck.read_entry(entry).map_or(0, |bytes| bytes.len());
            writeln!(out, "{slide}\t{kind}\t{}\t{size}\t{entry}", mime_type(entry))?;
        }
        return Ok(());
    };
    std::fs::create_dir_all(&dir)?;
    let entries: BTreeSet<&String> = items.iter().map(|(_, _, entry)| entry).collect();
    let (mut files, mut total) = (0_u64, 0_u64);
    for entry in entries {
        let Ok(bytes) = deck.read_entry(entry) else {
            eprintln!("kn: cannot read {entry}; skipped");
            continue;
        };
        let (name, bytes) = converted(entry, bytes, png);
        total += bytes.len() as u64;
        files += 1;
        std::fs::write(dir.join(name), bytes)?;
    }
    writeln!(out, "{}: {files} files, {total} bytes", dir.display())?;
    Ok(())
}

/// The file name (the entry's last part, made safe) and bytes to write; with `png`, a TIFF
/// or PDF that converts is written as PNG (a PDF as its first page, ADR 0028).
fn converted(entry: &str, bytes: Vec<u8>, png: bool) -> (String, Vec<u8>) {
    let name = keynote_render::safe_name(entry.rsplit('/').next().unwrap_or(entry));
    if !png || !matches!(mime_type(entry), "image/tiff" | "application/pdf") {
        return (name, bytes);
    }
    let bytes = keynote_render::browser_bytes(entry, bytes);
    if keynote_render::browser_mime(entry, &bytes) == "image/png" {
        let stem = name.rsplit_once('.').map_or(name.as_str(), |(stem, _)| stem);
        return (format!("{stem}.png"), bytes);
    }
    (name, bytes)
}

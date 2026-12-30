use std::io::Write;
use std::path::{Path, PathBuf};

use keynote_render::{deck_html, safe_name};

use crate::Failure;

/// `kn html FILE [-o DIR]`: writes `DIR/index.html` with every slide and the pictures and
/// movies it uses into `DIR/media/` (default DIR: the file name with `.html`).
pub(crate) fn run(args: &[String], out: &mut dyn Write) -> Result<(), Failure> {
    let mut path = None;
    let mut dir = None;
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "-o" | "--output" => {
                let value = rest
                    .next()
                    .ok_or_else(|| Failure::Usage("`-o` needs a DIR".into()))?;
                dir = Some(PathBuf::from(value));
            }
            flag if flag.starts_with('-') => return Err(Failure::Usage(format!("unknown option `{flag}`"))),
            file if path.is_none() => path = Some(Path::new(file)),
            _ => return Err(Failure::Usage("`kn html` takes one FILE".into())),
        }
    }
    let path = path.ok_or_else(|| Failure::Usage("`kn html` needs a FILE".into()))?;
    let dir = dir.unwrap_or_else(|| path.with_extension("html"));
    let mut deck = crate::open(path)?;
    let media_dir = dir.join("media");
    std::fs::create_dir_all(&media_dir)?;
    let entries: Vec<String> = deck
        .slides()
        .iter()
        .flat_map(|s| s.media.iter())
        .flat_map(|m| m.entry.iter().chain(m.poster.iter()).cloned())
        .collect();
    let mut written = 0;
    for entry in &entries {
        let target = media_dir.join(safe_name(entry));
        if target.exists() {
            continue;
        }
        if let Ok(bytes) = deck.read_entry(entry) {
            std::fs::write(target, bytes)?;
            written += 1;
        }
    }
    let title = path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let html = deck_html(&deck, &title, &|entry| format!("media/{}", safe_name(entry)));
    std::fs::write(dir.join("index.html"), html)?;
    std::fs::write(dir.join("viewer.js"), keynote_render::VIEWER_JS)?;
    writeln!(
        out,
        "{}: {} slides, {written} media files",
        dir.join("index.html").display(),
        deck.slides().len()
    )?;
    Ok(())
}

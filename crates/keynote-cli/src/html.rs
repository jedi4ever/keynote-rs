use std::io::Write;
use std::path::{Path, PathBuf};

use keynote_render::safe_name;

use crate::Failure;

/// `kn html FILE [-o DIR]`: writes `DIR/index.html` with every slide and the pictures and
/// movies it uses into `DIR/media/` (default DIR: the file name with `.html`).
pub(crate) fn run(args: &[String], out: &mut dyn Write) -> Result<(), Failure> {
    let mut path = None;
    let mut dir = None;
    let mut slides = String::from("all");
    let (mut print, mut thumbnails) = (false, false);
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
                rest.next()
                    .ok_or_else(|| Failure::Usage("`--slides` needs a list like 1-3,7".into()))?
                    .clone_into(&mut slides);
            }
            "--print" => print = true,
            "--thumbnails" => thumbnails = true,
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
    let indices = keynote_render::parse_slides(&slides, deck.slides().len()).map_err(Failure::Usage)?;
    let entries = keynote_render::used_entries_for(&deck, &indices);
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
    let html = keynote_render::deck_html_for(&deck, &title, &indices, &|entry| {
        format!("media/{}", safe_name(entry))
    });
    std::fs::write(dir.join("index.html"), html)?;
    std::fs::write(dir.join("viewer.js"), keynote_render::VIEWER_JS)?;
    if print {
        let page = keynote_render::print_html(
            &deck,
            &title,
            &indices,
            &|entry| format!("media/{}", safe_name(entry)),
            None,
        );
        std::fs::write(dir.join("print.html"), page)?;
    }
    if thumbnails {
        write_thumbnails(&mut deck, &indices, &dir.join("thumbnails"))?;
    }
    writeln!(
        out,
        "{}: {} slides, {written} media files",
        dir.join("index.html").display(),
        indices.len()
    )?;
    Ok(())
}

/// Keynote's thumbnail of each chosen slide as `DIR/N.EXT` (N counts from 1).
fn write_thumbnails(deck: &mut keynote::Presentation, indices: &[usize], dir: &Path) -> Result<(), Failure> {
    std::fs::create_dir_all(dir)?;
    let thumbnails: Vec<(usize, String)> = indices
        .iter()
        .filter_map(|&i| Some((i, deck.slides().get(i)?.thumbnail.clone()?)))
        .collect();
    for (index, entry) in thumbnails {
        let extension = entry.rsplit('.').next().unwrap_or("jpg").to_ascii_lowercase();
        if let Ok(bytes) = deck.read_entry(&entry) {
            std::fs::write(dir.join(format!("{}.{extension}", index + 1)), bytes)?;
        }
    }
    Ok(())
}

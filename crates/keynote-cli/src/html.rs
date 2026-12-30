use std::io::Write;
use std::path::{Path, PathBuf};

use keynote_render::prelude::{ExportOptions, PresentationExt};

use crate::Failure;

/// Above this many inlined bytes `--single-file` warns (it never cuts).
const LARGE_SINGLE_FILE: u64 = 50 * 1000 * 1000;

/// `kn html FILE [-o DIR]`: writes `DIR/index.html` with every slide and the pictures and
/// movies it uses into `DIR/media/` (default DIR: the file name with `.html`); with
/// `--single-file` one self-contained file instead.
pub(crate) fn run(args: &[String], out: &mut dyn Write) -> Result<(), Failure> {
    let mut path = None;
    let mut dir = None;
    let mut options = ExportOptions::default();
    let mut single = false;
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
            "--print" => options = options.print(true),
            "--thumbnails" => options = options.thumbnails(true),
            "--single-file" => single = true,
            flag if flag.starts_with('-') => return Err(Failure::Usage(format!("unknown option `{flag}`"))),
            file if path.is_none() => path = Some(Path::new(file)),
            _ => return Err(Failure::Usage("`kn html` takes one FILE".into())),
        }
    }
    let path = path.ok_or_else(|| Failure::Usage("`kn html` needs a FILE".into()))?;
    if single && (options.writes_print() || options.writes_thumbnails()) {
        return Err(Failure::Usage(
            "`--single-file` writes one file: no `--print` or `--thumbnails`".into(),
        ));
    }
    let dir = dir.unwrap_or_else(|| path.with_extension("html"));
    let mut deck = crate::open(path)?;
    // A bad selection is a usage error, before anything is written.
    options
        .indices(&deck)
        .map_err(|e| Failure::Usage(e.to_string()))?;
    if single {
        return single_file(&mut deck, &dir, &options, out);
    }
    let folder = deck
        .write_html_dir_with(&dir, &options)
        .map_err(|e| Failure::Runtime(format!("{}: {e}", dir.display())))?;
    writeln!(
        out,
        "{}: {} slides, {} media files",
        folder.index.display(),
        folder.slides,
        folder.media_files
    )?;
    Ok(())
}

/// `--single-file`: the page with everything inlined, at `file`.
fn single_file(
    deck: &mut keynote::Presentation,
    file: &Path,
    options: &ExportOptions,
    out: &mut dyn Write,
) -> Result<(), Failure> {
    let page = deck
        .to_single_file_html_with(options)
        .map_err(|e| Failure::Usage(e.to_string()))?;
    if page.inlined_bytes > LARGE_SINGLE_FILE {
        eprintln!(
            "kn: warning: {} inlines {} MB of pictures and movies ({} MB movies); nothing was left out",
            file.display(),
            page.inlined_bytes / 1_000_000,
            page.movie_bytes / 1_000_000
        );
    }
    std::fs::write(file, &page.html)?;
    let slides = options.indices(deck).map_or(0, |i| i.len());
    writeln!(
        out,
        "{}: {slides} slides, {} bytes of media inlined",
        file.display(),
        page.inlined_bytes
    )?;
    Ok(())
}

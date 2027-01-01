//! `kn movie`: the deck as a slideshow movie, a chapter per slide.
//!
//! Two programs the user has installed do the work, neither is part of `kn`: a Chrome or
//! Chromium draws each slide (the same page `kn html --print` writes, one slide per run)
//! and `ffmpeg` writes the movie. Stills only: no builds, transitions, sound or playing
//! movies (docs/cli.md).

use std::io::Write;
use std::path::{Path, PathBuf};

use keynote_render::prelude::{ExportOptions, PresentationExt};

use crate::movie_tools::{self as tools, Tools};
use crate::Failure;

/// Seconds a slide shows when `--seconds` is not given.
const SECONDS: f64 = 5.0;

struct Request<'a> {
    path: &'a Path,
    output: Option<PathBuf>,
    seconds: f64,
    width: Option<u32>,
    options: ExportOptions,
}

fn parse(args: &[String]) -> Result<Request<'_>, Failure> {
    let usage = |text: &str| Failure::Usage(text.to_owned());
    let (mut path, mut output, mut seconds, mut width) = (None, None, SECONDS, None);
    let mut options = ExportOptions::default();
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        let mut value = |what: &str| rest.next().ok_or_else(|| usage(&format!("`{arg}` needs {what}")));
        match arg.as_str() {
            "-o" | "--output" => output = Some(PathBuf::from(value("a FILE")?)),
            "--slides" => options = options.slide_list(value("a list like 1-3,7")?),
            "--seconds" => {
                seconds = value("a number")?.parse().unwrap_or(0.0);
                if !(seconds.is_finite() && seconds > 0.0) {
                    return Err(usage("`--seconds` needs a number above 0, e.g. 5 or 2.5"));
                }
            }
            "--width" => {
                width = value("a number of pixels")?.parse().ok().filter(|w| *w >= 16);
                if width.is_none() {
                    return Err(usage("`--width` needs a number of pixels, e.g. 1280"));
                }
            }
            flag if flag.starts_with('-') => return Err(usage(&format!("unknown option `{flag}`"))),
            file if path.is_none() => path = Some(Path::new(file)),
            _ => return Err(usage("`kn movie` takes one FILE")),
        }
    }
    let path = path.ok_or_else(|| usage("`kn movie` needs a FILE"))?;
    Ok(Request {
        path,
        output,
        seconds,
        width,
        options,
    })
}

/// `kn movie [-o FILE.mov] [--seconds N] [--slides LIST] [--width PX] FILE`.
pub(crate) fn run(args: &[String], out: &mut dyn Write) -> Result<(), Failure> {
    let request = parse(args)?;
    let mut deck = crate::open(request.path)?;
    let listed = request
        .options
        .indices(&deck)
        .map_err(|e| Failure::Usage(e.to_string()))?;
    // Slides skipped in the show are left out, as in Keynote's own export.
    let shown: Vec<usize> = listed
        .into_iter()
        .filter(|i| !deck.slides()[*i].skipped)
        .collect();
    if shown.is_empty() {
        return Err(Failure::Runtime("no slides to show (all skipped)".into()));
    }
    // Both helpers are found before anything is written.
    let tools = Tools::find().map_err(Failure::Runtime)?;
    let output = request
        .output
        .unwrap_or_else(|| request.path.with_extension("mov"));
    let output = std::env::current_dir()?.join(output);

    let work = crate::browser::WorkDir::new("movie")?;
    deck.write_html_dir_with(work.path(), &request.options)
        .map_err(|e| Failure::Runtime(format!("{}: {e}", work.path().display())))?;
    let size = deck.slide_size().unwrap_or(keynote::Size {
        width: 1024.0,
        height: 768.0,
    });
    // Whole pixels: the slide is drawn at its own size.
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let pixels = (
        size.width.round().max(16.0) as u32,
        size.height.round().max(16.0) as u32,
    );
    let title = request.options.title_for(&deck).to_owned();
    let mut chapters = Vec::new();
    for index in &shown {
        let number = index + 1;
        let page =
            keynote_render::print_html(&deck, &title, &[*index], &|e| keynote_render::media_path(e), None);
        let page = page.replacen("</head>", &format!("{}</head>", tools::FILL_WINDOW), 1);
        std::fs::write(work.path().join(format!("{number}.html")), page)?;
        tools
            .draw(work.path(), number, pixels)
            .map_err(Failure::Runtime)?;
        let name = deck.slides()[*index].title().filter(|t| !t.trim().is_empty());
        chapters.push((number, name.unwrap_or_else(|| format!("Slide {number}"))));
    }
    let numbers: Vec<usize> = chapters.iter().map(|(n, _)| *n).collect();
    std::fs::write(
        work.path().join("slides.txt"),
        tools::slide_list(&numbers, request.seconds),
    )?;
    std::fs::write(
        work.path().join("chapters.txt"),
        tools::chapter_list(&chapters, request.seconds),
    )?;
    tools
        .encode(work.path(), &output, request.width)
        .map_err(Failure::Runtime)?;

    #[expect(clippy::cast_precision_loss)]
    let total = request.seconds * shown.len() as f64;
    let count = shown.len();
    let total = tools::plain(total);
    writeln!(
        out,
        "{}: {count} slides, {total} seconds, {count} chapters",
        output.display()
    )?;
    Ok(())
}

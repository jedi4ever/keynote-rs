//! `kn pdf`: the deck as a PDF, one slide per page at the slide's size.
//!
//! A Chrome or Chromium the user has installed prints the page `kn html --print` writes;
//! it is not part of `kn` (`browser.rs`). What the PDF shows is what that page shows.

use std::io::Write;
use std::path::{Path, PathBuf};

use keynote_render::prelude::{ExportOptions, PresentationExt};

use crate::browser::{Browser, WorkDir};
use crate::Failure;

/// `kn pdf [-o FILE.pdf] [--slides LIST] FILE`.
pub(crate) fn run(args: &[String], out: &mut dyn Write) -> Result<(), Failure> {
    let usage = |text: &str| Failure::Usage(text.to_owned());
    let (mut path, mut output) = (None, None);
    let mut options = ExportOptions::default();
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        let mut value = |what: &str| rest.next().ok_or_else(|| usage(&format!("`{arg}` needs {what}")));
        match arg.as_str() {
            "-o" | "--output" => output = Some(PathBuf::from(value("a FILE")?)),
            "--slides" => options = options.slide_list(value("a list like 1-3,7")?),
            flag if flag.starts_with('-') => return Err(usage(&format!("unknown option `{flag}`"))),
            file if path.is_none() => path = Some(Path::new(file)),
            _ => return Err(usage("`kn pdf` takes one FILE")),
        }
    }
    let path = path.ok_or_else(|| usage("`kn pdf` needs a FILE"))?;
    let mut deck = crate::open(path)?;
    let listed = options
        .indices(&deck)
        .map_err(|e| Failure::Usage(e.to_string()))?;
    // Slides skipped in the show are left out, as in Keynote's own export.
    let shown: Vec<String> = listed
        .into_iter()
        .filter(|i| !deck.slides()[*i].skipped)
        .map(|i| (i + 1).to_string())
        .collect();
    if shown.is_empty() {
        return Err(Failure::Runtime("no slides to print (all skipped)".into()));
    }
    // The browser is found before anything is written.
    let browser = Browser::find("pdf", "prints the slides").map_err(Failure::Runtime)?;
    let output = output.unwrap_or_else(|| path.with_extension("pdf"));
    let output = std::env::current_dir()?.join(output);

    let work = WorkDir::new("pdf")?;
    let options = options.slide_list(&shown.join(",")).print(true);
    deck.write_html_dir_with(work.path(), &options)
        .map_err(|e| Failure::Runtime(format!("{}: {e}", work.path().display())))?;
    // Printed into the scratch folder first: a failed print leaves no half-written file.
    let printed = work.path().join("deck.pdf");
    let job = [
        "--no-pdf-header-footer".to_owned(),
        "--virtual-time-budget=10000".to_owned(),
        format!("--print-to-pdf={}", printed.display()),
    ];
    browser
        .run(work.path(), "print.html", &job, &printed)
        .map_err(Failure::Runtime)?;
    if !std::fs::read(&printed)?.starts_with(b"%PDF") {
        return Err(Failure::Runtime("the browser wrote no PDF".into()));
    }
    std::fs::copy(&printed, &output).map_err(|e| Failure::Runtime(format!("{}: {e}", output.display())))?;
    writeln!(out, "{}: {} pages", output.display(), shown.len())?;
    Ok(())
}

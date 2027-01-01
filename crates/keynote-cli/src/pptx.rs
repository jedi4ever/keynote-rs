//! `kn pptx`: the deck as a PowerPoint file (ADR 0049, `docs/pptx.md`).
//!
//! Level 1: static slides, every object placed directly on its slide (`keynote-pptx` maps
//! the model, `pptx-writer` writes the package). What the deck holds that the file cannot
//! show is counted and printed as one line on standard error.

use std::io::Write;
use std::path::{Path, PathBuf};

use keynote_render::prelude::ExportOptions;

use crate::Failure;

/// `kn pptx [-o FILE.pptx] [--slides LIST] FILE`.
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
            _ => return Err(usage("`kn pptx` takes one FILE")),
        }
    }
    let path = path.ok_or_else(|| usage("`kn pptx` needs a FILE"))?;
    let mut deck = crate::open(path)?;
    let listed = options
        .indices(&deck)
        .map_err(|e| Failure::Usage(e.to_string()))?;
    let conversion = keynote_pptx::convert(&mut deck, &listed);
    let output = output.unwrap_or_else(|| path.with_extension("pptx"));
    let bytes = conversion
        .presentation
        .to_bytes()
        .map_err(|e| Failure::Runtime(format!("{}: {e}", output.display())))?;
    std::fs::write(&output, bytes).map_err(|e| Failure::Runtime(format!("{}: {e}", output.display())))?;
    writeln!(
        out,
        "{}: {} slides",
        output.display(),
        conversion.presentation.slides.len()
    )?;
    if let Some(line) = conversion.left_out.summary() {
        eprintln!("kn pptx: not carried over: {line}");
    }
    Ok(())
}

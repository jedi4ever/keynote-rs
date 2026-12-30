use std::io::Write;
use std::path::Path;

use crate::Failure;

/// Prints every slide as `--- slide N ---`, its text blocks (one paragraph per line, a blank
/// line between blocks) and, with `--notes`, its speaker notes after `notes:`.
pub(crate) fn run(args: &[String], out: &mut dyn Write) -> Result<(), Failure> {
    let mut notes = false;
    let mut path = None;
    for arg in args {
        match arg.as_str() {
            "--notes" => notes = true,
            flag if flag.starts_with('-') => return Err(Failure::Usage(format!("unknown option `{flag}`"))),
            file if path.is_none() => path = Some(Path::new(file)),
            _ => return Err(Failure::Usage("`kn text` takes one FILE".into())),
        }
    }
    let path = path.ok_or_else(|| Failure::Usage("`kn text` needs a FILE".into()))?;
    let deck = crate::open(path)?;
    for (index, slide) in deck.slides().iter().enumerate() {
        writeln!(out, "--- slide {} ---", index + 1)?;
        for (number, block) in slide.text.iter().enumerate() {
            if number > 0 {
                writeln!(out)?;
            }
            for paragraph in &block.paragraphs {
                writeln!(out, "{}", paragraph.replace('\u{2028}', "\n"))?;
            }
        }
        if notes && !slide.notes.is_empty() {
            writeln!(out, "notes:")?;
            for paragraph in &slide.notes {
                writeln!(out, "{}", paragraph.replace('\u{2028}', "\n"))?;
            }
        }
    }
    Ok(())
}

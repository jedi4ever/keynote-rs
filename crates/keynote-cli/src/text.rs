use std::io::Write;
use std::path::Path;

use crate::Failure;

/// Prints every slide as `--- slide N ---`, its text blocks (one paragraph per line, a blank
/// line between blocks), with `--notes` its speaker notes after `notes:`, and with
/// `--comments` each comment after `comment:` or `comment (AUTHOR, TIME, on WHAT):`.
/// `--frames` prints each block's and comment's frame, `--styles` each paragraph's runs
/// with their styles.
pub(crate) fn run(args: &[String], out: &mut dyn Write) -> Result<(), Failure> {
    let mut notes = false;
    let mut comments = false;
    let mut frames = false;
    let mut styles = false;
    let mut path = None;
    for arg in args {
        match arg.as_str() {
            "--notes" => notes = true,
            "--comments" => comments = true,
            "--frames" => frames = true,
            "--styles" => styles = true,
            flag if flag.starts_with('-') => return Err(Failure::Usage(format!("unknown option `{flag}`"))),
            file if path.is_none() => path = Some(Path::new(file)),
            _ => return Err(Failure::Usage("`kn text` takes one FILE".into())),
        }
    }
    let path = path.ok_or_else(|| Failure::Usage("`kn text` needs a FILE".into()))?;
    let deck = crate::open(path)?;
    for (index, slide) in deck.slides().iter().enumerate() {
        let master = deck.master_of(slide).and_then(|m| m.name.as_deref());
        match master {
            Some(name) => writeln!(out, "--- slide {} ({name}) ---", index + 1)?,
            None => writeln!(out, "--- slide {} ---", index + 1)?,
        }
        // A block holding only pictures has no plain text (ADR 0050): skipped unless styled.
        let blocks = slide
            .text
            .iter()
            .filter(|b| styles || !b.paragraphs.is_empty() || b.styled.is_empty());
        for (number, block) in blocks.enumerate() {
            if number > 0 {
                writeln!(out)?;
            }
            if let (true, Some(f)) = (frames, block.frame) {
                writeln!(out, "[frame {} {} {} {}]", f.x, f.y, f.width, f.height)?;
            }
            if styles {
                for paragraph in &block.styled {
                    writeln!(out, "{}", crate::styles::describe(paragraph))?;
                }
            } else {
                for paragraph in &block.paragraphs {
                    writeln!(out, "{}", paragraph.replace('\u{2028}', "\n"))?;
                }
            }
        }
        if notes && !slide.notes.is_empty() {
            writeln!(out, "notes:")?;
            for paragraph in &slide.notes {
                writeln!(out, "{}", paragraph.replace('\u{2028}', "\n"))?;
            }
        }
        if comments {
            for comment in &slide.comments {
                match comment.heading().as_str() {
                    "" => writeln!(out, "comment:")?,
                    heading => writeln!(out, "comment ({heading}):")?,
                }
                if let (true, Some(f)) = (frames, comment.frame) {
                    writeln!(out, "[frame {} {} {} {}]", f.x, f.y, f.width, f.height)?;
                }
                for paragraph in &comment.paragraphs {
                    writeln!(out, "{}", paragraph.replace('\u{2028}', "\n"))?;
                }
            }
        }
    }
    Ok(())
}

use std::io::Write;
use std::path::Path;

use crate::Failure;

pub(crate) fn run(path: &Path, out: &mut dyn Write) -> Result<(), Failure> {
    let deck = crate::open(path)?;
    writeln!(out, "generation: {}", deck.generation().name())?;
    writeln!(out, "container: {:?}", deck.shape())?;
    writeln!(out, "entries: {}", deck.entry_names().count())?;
    writeln!(out, "slides: {}", deck.slides().len())?;
    writeln!(
        out,
        "skipped slides: {}",
        deck.slides().iter().filter(|s| s.skipped).count()
    )?;
    writeln!(out, "masters: {}", deck.masters().len())?;
    if let Some(protection) = deck.protection() {
        let scheme = match protection.scheme {
            keynote::ProtectionScheme::Iwork09 => "iWork '09 lock",
            keynote::ProtectionScheme::Iwork13 => "iWork '13+ lock",
        };
        match &protection.hint {
            Some(hint) => writeln!(out, "password protected: yes ({scheme}, hint: {hint})")?,
            None => writeln!(out, "password protected: yes ({scheme})")?,
        }
    }
    let info = deck.info();
    let facts = [
        ("title", &info.title),
        ("authors", &info.authors),
        ("keywords", &info.keywords),
        ("comment", &info.comment),
    ];
    for (label, value) in facts {
        if let Some(value) = value {
            writeln!(out, "{label}: {value}")?;
        }
    }
    crate::info_show::write(&deck, out)?;
    if let Some(xml) = deck.apxl() {
        writeln!(out, "apxl bytes: {}", xml.len())?;
    }
    if let Some(store) = deck.objects() {
        writeln!(out, "objects: {}", store.len())?;
        for name in store.opaque_components() {
            writeln!(out, "opaque component: {name}")?;
        }
        for (name, error) in store.damaged_components() {
            writeln!(out, "damaged component: {name}: {error}")?;
        }
    }
    Ok(())
}

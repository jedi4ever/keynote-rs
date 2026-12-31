//! The password for protected presentations (ADR 0044): `--password PASSWORD` (or
//! `--password=PASSWORD`) anywhere after the command, else the `KN_PASSWORD` variable, which
//! keeps it out of the shell history.

use std::path::Path;
use std::sync::OnceLock;

use crate::Failure;

static PASSWORD: OnceLock<Option<String>> = OnceLock::new();

/// `args` without the password option; remembers the password for [`open_deck`].
pub(crate) fn take(args: &[String]) -> Result<Vec<String>, Failure> {
    let mut kept = Vec::with_capacity(args.len());
    let mut given = None;
    let mut items = args.iter();
    while let Some(arg) = items.next() {
        if arg == "--password" {
            let value = items
                .next()
                .ok_or_else(|| Failure::Usage("`--password` needs a value".to_owned()))?;
            given = Some(value.clone());
        } else if let Some(value) = arg.strip_prefix("--password=") {
            given = Some(value.to_owned());
        } else {
            kept.push(arg.clone());
        }
    }
    let password = given.or_else(|| std::env::var("KN_PASSWORD").ok().filter(|p| !p.is_empty()));
    let _ = PASSWORD.set(password);
    Ok(kept)
}

/// Opens `path`, with the password when one was given.
pub(crate) fn open_deck(path: &Path) -> Result<keynote::Presentation, keynote::KeynoteError> {
    match PASSWORD.get().and_then(Option::as_deref) {
        Some(password) => keynote::open_with_password(path, password),
        None => keynote::open_with(path, &keynote::Limits::default()),
    }
}

/// The message for a deck that could not be opened, saying how to give a password.
pub(crate) fn message(path: &Path, error: &keynote::KeynoteError) -> String {
    let advice = match error {
        keynote::KeynoteError::PasswordProtected { .. } => {
            "; give its password with --password PASSWORD or the KN_PASSWORD environment variable"
        }
        _ => "",
    };
    format!("{}: {error}{advice}", path.display())
}

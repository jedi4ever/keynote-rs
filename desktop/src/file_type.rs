//! Which decks the app opens: the extension it registers, and the paths it is started with
//! (Linux and Windows file associations run `keynote-viewer FILE...`).

use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// File name extensions registered for the viewer (`tauri.conf.json`, `Info.plist`) and
/// offered by the Open panel. `.zip` opens too (a zipped package), but is not claimed.
pub const DECK_EXTENSIONS: [&str; 1] = ["key"];
/// What the File > Open panel filters for.
pub const OPEN_PANEL_EXTENSIONS: [&str; 2] = ["key", "zip"];

/// The folder relative command-line paths mean. An `AppImage` runs the app from inside its
/// image (its `AppRun` changes the working folder) and keeps the caller's folder in `OWD`
/// (mounted) or only in the inherited `PWD` (`APPIMAGE_EXTRACT_AND_RUN`); elsewhere the
/// current folder is right (`None`).
#[must_use]
pub fn caller_dir(
    appimage: Option<OsString>,
    owd: Option<OsString>,
    pwd: Option<OsString>,
) -> Option<PathBuf> {
    let owd = owd.filter(|d| !d.is_empty());
    appimage
        .and(owd.or(pwd))
        .filter(|d| !d.is_empty())
        .map(PathBuf::from)
}

/// The decks among the command-line arguments (without the program name): options such as
/// macOS's `-psn_0_123` are skipped, `file://` URLs become paths, relative paths are taken
/// from `base` when given. Whether each one is a readable file or folder is checked when it
/// is granted.
#[must_use]
pub fn paths_from_args<I: IntoIterator<Item = OsString>>(args: I, base: Option<&Path>) -> Vec<PathBuf> {
    args.into_iter()
        .filter_map(|arg| {
            let text = arg.to_string_lossy();
            if text.starts_with('-') || text.is_empty() {
                None
            } else if text.starts_with("file://") {
                tauri::Url::parse(&text).ok()?.to_file_path().ok()
            } else {
                let path = PathBuf::from(arg);
                Some(match base {
                    Some(dir) if path.is_relative() => dir.join(path),
                    _ => path,
                })
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str], base: Option<&Path>) -> Vec<PathBuf> {
        paths_from_args(list.iter().map(OsString::from), base)
    }

    #[cfg(unix)] // file:///tmp/... is no Windows path
    #[test]
    fn options_are_skipped_and_file_urls_become_paths() {
        assert_eq!(
            args(
                &["-psn_0_42", "talk.key", "", "file:///tmp/a%20b.key", "--x"],
                None
            ),
            [PathBuf::from("talk.key"), PathBuf::from("/tmp/a b.key")]
        );
    }

    #[cfg(unix)]
    #[test]
    fn relative_paths_of_an_appimage_mean_the_callers_folder() {
        let k = || Some(OsString::from("/x/K.AppImage"));
        let base = caller_dir(k(), Some("/home/u/decks".into()), Some("/x/usr".into()));
        assert_eq!(base.as_deref(), Some(Path::new("/home/u/decks")));
        assert_eq!(
            args(&["talk.key", "/abs/old.key"], base.as_deref()),
            [
                PathBuf::from("/home/u/decks/talk.key"),
                PathBuf::from("/abs/old.key")
            ]
        );
        let extracted = caller_dir(k(), None, Some("/home/u".into()));
        assert_eq!(
            extracted.as_deref(),
            Some(Path::new("/home/u")),
            "PWD when no OWD"
        );
        assert_eq!(
            caller_dir(None, Some("/home/u".into()), None),
            None,
            "not an AppImage"
        );
        assert_eq!(caller_dir(k(), None, None), None);
    }
}

//! Document-level facts next to the show settings (ADR 0044; facts: `docs/format/apxl.md`,
//! `apxl1.md`, `keynote-iwa.md` and `package.md`): the format version Keynote 2-5 writes on
//! `key:presentation`, the builds of Keynote that saved the file (`buildVersionHistory.plist`),
//! Keynote 1's application and time stamp, Keynote 6+'s language and locale.

use iwork_core::package::Package;
use iwork_core::ObjectStore;

use crate::show_settings::{self, ShowSettings};
use crate::Generation;

/// Facts the document stores about itself, where stored.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DocumentFacts {
    /// Keynote 2-5 `key:version` of `key:presentation`, as stored (e.g. `92008102400`).
    pub format_version: Option<String>,
    /// The builds of Keynote that saved the file, oldest first, as stored.
    pub build_history: Vec<String>,
    /// Keynote 1: the application name and version (`Keynote 92`).
    pub application: Option<String>,
    /// Keynote 1: the metadata time stamp, as stored.
    pub time_stamp: Option<String>,
    /// Keynote 6+: the document's language (a language tag such as `en-GB`).
    pub language: Option<String>,
    /// Keynote 6+: the locale identifier stored with it (such as `en_FR`).
    pub locale: Option<String>,
}

const HISTORY_ENTRIES: [&str; 2] = ["buildVersionHistory.plist", "Metadata/BuildVersionHistory.plist"];
const DOCUMENT_SETTINGS_FIELD: u32 = 3;

/// The facts and show settings of a deck, read once when it is opened.
pub(crate) fn read(
    generation: Generation,
    apxl: Option<&[u8]>,
    store: Option<&ObjectStore>,
    package: &mut Package,
) -> (DocumentFacts, ShowSettings) {
    let mut facts = DocumentFacts {
        build_history: HISTORY_ENTRIES
            .iter()
            .find_map(|name| package.read(name).ok())
            .map(|plist| plist_strings(&plist))
            .unwrap_or_default(),
        ..DocumentFacts::default()
    };
    let mut show = ShowSettings::default();
    match (generation, apxl, store) {
        (Generation::Apxl2, Some(xml), _) => {
            let attributes = presentation_attributes(xml);
            facts.format_version = attributes
                .iter()
                .find(|(n, _)| n == "version")
                .map(|(_, v)| v.clone());
            show = show_settings::from_apxl(&attributes);
        }
        (Generation::Apxl1, Some(xml), _) => keynote_1(xml, &mut facts),
        (Generation::Iwa, _, Some(store)) => {
            let settings = store
                .get(1)
                .and_then(|o| o.message(0))
                .and_then(|d| d.message(DOCUMENT_SETTINGS_FIELD));
            if let Some(settings) = settings {
                facts.language = settings.string(3).map(str::to_owned);
                facts.locale = settings.message(1).and_then(|l| l.string(4)).map(str::to_owned);
            }
            if let Some(stored) = crate::iwa_slide_tree::show(store) {
                show = show_settings::from_show(&stored);
            }
        }
        _ => {}
    }
    (facts, show)
}

/// The `string` values of an XML property list (the build history is an array of them).
fn plist_strings(plist: &[u8]) -> Vec<String> {
    let Ok(root) = crate::xml_tree::parse(plist) else {
        return Vec::new();
    };
    let mut strings = Vec::new();
    root.find_all("string", &mut strings);
    strings
        .iter()
        .map(|s| s.text())
        .filter(|s| !s.is_empty())
        .collect()
}

/// The attributes of the `key:presentation` start tag, `(local name, value)`.
fn presentation_attributes(xml: &[u8]) -> Vec<(String, String)> {
    let Some(start) = xml.windows(17).position(|w| w == b"<key:presentation") else {
        return Vec::new();
    };
    let Some(length) = xml[start..].iter().position(|b| *b == b'>') else {
        return Vec::new();
    };
    let tag = &xml[start..start + length];
    let tag = tag.strip_suffix(b"/").unwrap_or(tag);
    let element = [tag, b"/>".as_slice()].concat();
    crate::xml_tree::parse(&element)
        .ok()
        .map(|root| root.attributes().to_vec())
        .unwrap_or_default()
}

/// Keynote 1 `metadata`: `application-name`, `application-version`, `time-stamp`.
fn keynote_1(xml: &[u8], facts: &mut DocumentFacts) {
    let find = |needle: &[u8], from: usize| {
        xml.get(from..)?
            .windows(needle.len())
            .position(|w| w == needle)
            .map(|p| p + from)
    };
    let Some(start) = find(b"<metadata>", 0) else {
        return;
    };
    let Some(end) = find(b"</metadata>", start) else {
        return;
    };
    let Ok(metadata) = crate::xml_tree::parse(&xml[start..end + b"</metadata>".len()]) else {
        return;
    };
    let text = |name: &str| {
        metadata
            .child(name)
            .map(|e| e.text().trim().to_owned())
            .filter(|t| !t.is_empty())
    };
    facts.application = match (text("application-name"), text("application-version")) {
        (Some(name), Some(version)) => Some(format!("{name} {version}")),
        (name, version) => name.or(version),
    };
    facts.time_stamp = text("time-stamp");
}

//! Document facts vs libetonyek (ADR 0039): `setDocumentMetaData` (`dc:subject` = our
//! title, `meta:initial-creator` = authors, `meta:keyword` = keywords, `librevenge:comments`
//! = comment) against `Presentation::info`, for every file with a trace.

use std::path::Path;

use keynote::Presentation;

const KEYS: [&str; 4] = [
    "dc:subject",
    "meta:initial-creator",
    "meta:keyword",
    "librevenge:comments",
];

/// The value of `key` in a call whose values may hold `, ` (keywords do): a value ends
/// where the next `, prefix:name: ` starts.
pub(crate) fn value<'a>(call: &'a str, key: &str) -> Option<&'a str> {
    let at = call.find(&format!("{key}: "))? + key.len() + 2;
    let rest = &call[at..];
    let rest = rest.strip_suffix(')').unwrap_or(rest);
    let mut end = rest.len();
    for (index, _) in rest.match_indices(", ") {
        let next = &rest[index + 2..];
        let name = next.split(": ").next().unwrap_or("");
        let attribute = name.contains(':')
            && name
                .chars()
                .all(|c| c.is_ascii_lowercase() || c == ':' || c == '-');
        if attribute && next.len() > name.len() {
            end = index;
            break;
        }
    }
    Some(&rest[..end])
}

fn theirs(path: &Path) -> Option<Vec<Option<String>>> {
    let mut raw = path.as_os_str().to_owned();
    raw.push(".raw");
    let trace = std::fs::read_to_string(raw).ok()?;
    let call = trace
        .lines()
        .map(str::trim_start)
        .map(|l| l.strip_prefix("RawPainter::").unwrap_or(l))
        .find(|l| l.starts_with("setDocumentMetaData("))?;
    Some(KEYS.iter().map(|k| value(call, k).map(str::to_owned)).collect())
}

/// `(same, example, pin)`; `None` without a trace.
pub(crate) fn compare_deck(deck: &Presentation, path: &Path) -> Option<(bool, Option<String>, String)> {
    let theirs = theirs(path)?;
    let info = deck.info().clone();
    let ours = vec![info.title, info.authors, info.keywords, info.comment];
    let pin = crate::pin::pin(&ours, &theirs);
    let same = ours == theirs;
    let example = (!same).then(|| format!("ours {ours:?} libetonyek {theirs:?}"));
    Some((same, example, pin))
}

#[cfg(test)]
mod tests {
    #[test]
    fn keywords_keep_their_commas() {
        let call = "setDocumentMetaData(dc:subject: Metadata test, meta:keyword: metadata, test)";
        assert_eq!(super::value(call, "meta:keyword"), Some("metadata, test"));
        assert_eq!(super::value(call, "dc:subject"), Some("Metadata test"));
    }
}

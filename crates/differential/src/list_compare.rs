//! List paragraphs vs libetonyek: per deck (masters excluded) the sequence of list items
//! with a visible label, each as level + label kind (`bullet X`, `number (_)`). Notes are
//! left out (ours are plain text so far).

use std::path::Path;

use keynote::{ListLabel, Presentation};

use crate::oracle_styles::attribute;

/// Number punctuation as `prefix_suffix`: `3.` -> `_.`, `(iv)` -> `(_)`, `B)` -> `_)`.
fn punctuation(label: &str) -> String {
    let prefix = if label.starts_with('(') { "(" } else { "" };
    let suffix = label
        .chars()
        .last()
        .filter(|c| matches!(c, '.' | ')'))
        .map(String::from)
        .unwrap_or_default();
    format!("{prefix}_{suffix}")
}

/// Our list items. For Keynote 2-5 the label is the one of the level above: libetonyek
/// reads `sf:list-level` N from label item N - 1 where Keynote draws item N (ADR 0021), so
/// the same file facts are compared one item apart (ADR 0026).
fn ours(deck: &Presentation) -> Vec<String> {
    let shifted = deck.generation() == keynote::Generation::Apxl2;
    let paragraphs = deck
        .slides()
        .iter()
        .flat_map(|s| s.text.iter())
        .flat_map(|b| b.styled.iter());
    paragraphs
        .filter_map(|p| {
            let label = if shifted { &p.parent_label } else { &p.label };
            let label = match label.as_ref()? {
                ListLabel::Bullet(text) if text.trim().is_empty() => return None,
                ListLabel::Bullet(text) => format!("bullet {text}"),
                ListLabel::Image(_) => "picture".to_owned(),
                ListLabel::Number(text) => format!("number {}", punctuation(text)),
            };
            Some(format!("{} {label}", p.level + 1))
        })
        .collect()
}

fn theirs(path: &Path) -> Option<Vec<String>> {
    let mut raw = path.as_os_str().to_owned();
    raw.push(".raw");
    let trace = std::fs::read_to_string(raw).ok()?;
    let mut levels: Vec<(String, Option<String>)> = Vec::new();
    let mut out = Vec::new();
    let mut master = false;
    let mut pending: Option<String> = None;
    for line in trace.lines() {
        let call = line.trim_start();
        let call = call.strip_prefix("RawPainter::").unwrap_or(call);
        let name = call.split(['(', ' ']).next().unwrap_or("");
        match name {
            "startMasterSlide" | "startNotes" => master = true,
            "endMasterSlide" | "endNotes" => master = false,
            "openUnorderedListLevel" | "openOrderedListLevel" => {
                let level = attribute(call, "librevenge:level").unwrap_or("1").to_owned();
                let label = if name == "openOrderedListLevel" {
                    let prefix = attribute(call, "style:num-prefix").unwrap_or("");
                    let suffix = attribute(call, "style:num-suffix").unwrap_or("");
                    Some(format!("number {prefix}_{suffix}"))
                } else {
                    attribute(call, "text:bullet-char")
                        .filter(|c| !c.trim().is_empty())
                        .map(|c| format!("bullet {c}"))
                };
                levels.push((level, label));
            }
            "closeUnorderedListLevel" | "closeOrderedListLevel" => {
                levels.pop();
            }
            // Items count once they hold text: libetonyek adds empty items for skipped levels.
            "openListElement" if !master => {
                pending = levels
                    .last()
                    .and_then(|(level, label)| Some(format!("{level} {}", label.as_ref()?)));
            }
            "insertText" | "insertSpace" | "insertTab" if !master => {
                let text = call
                    .strip_prefix("insertText(")
                    .and_then(|t| t.strip_suffix(')'))
                    .unwrap_or("");
                if name == "insertText" && !text.trim().is_empty() {
                    out.extend(pending.take());
                }
            }
            _ => {}
        }
    }
    Some(out)
}

/// `(same, example, pin)`; `None` when neither side has list items or there is no trace, and for
/// Keynote 1, whose bullets libetonyek prints as plain paragraphs (ADR 0030).
pub(crate) fn compare_deck(deck: &Presentation, path: &Path) -> Option<(bool, Option<String>, String)> {
    if deck.generation() == keynote::Generation::Apxl1 {
        return None;
    }
    let theirs = theirs(path)?;
    let ours = ours(deck);
    if theirs.is_empty() && ours.is_empty() {
        return None;
    }
    let pin = crate::pin::pin(&ours, &theirs);
    // A picture bullet that libetonyek could not load is printed as a plain bullet.
    let same_item = |a: &String, b: &String| {
        a == b
            || (a.ends_with(" picture")
                && b.starts_with(a.split(' ').next().unwrap_or(""))
                && b.contains("bullet"))
    };
    if ours.len() == theirs.len() && ours.iter().zip(&theirs).all(|(a, b)| same_item(a, b)) {
        return Some((true, None, pin));
    }
    let index = ours
        .iter()
        .zip(&theirs)
        .position(|(a, b)| !same_item(a, b))
        .unwrap_or(ours.len().min(theirs.len()));
    let example = format!(
        "item {}: ours {:?} libetonyek {:?} ({} vs {} items)",
        index + 1,
        ours.get(index),
        theirs.get(index),
        ours.len(),
        theirs.len()
    );
    Some((false, Some(example), pin))
}

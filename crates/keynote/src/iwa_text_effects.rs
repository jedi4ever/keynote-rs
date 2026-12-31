//! Keynote 6+ character effects (ADR 0038; facts: `docs/format/keynote-iwa.md`, "Character
//! effects"). Character properties (style field 11): 9 language, 10 superscript (0 normal,
//! 1 super, 2 sub), 11 underline / 12 strike-through (0 none, 1 single, 2 double),
//! 13 capitals (0 none, 1 all, 2 small, 3 title), 14 baseline shift (points), 19 outline
//! width (> 0 = outlined), 21 shadow, 26 highlight colour, 27 tracking (fraction of the
//! font size). The text storage's field 19 is a language table `{1: index, 2: tag}*`.

use iwork_core::protobuf::Message;

use crate::{Capitals, Script, TextEffects, TextLine};

/// The first stored value of `read` along `chains` (character style chain first).
fn first<'m, T>(chains: &[&[Message<'m>]], read: impl Fn(&Message<'m>) -> Option<T>) -> Option<T> {
    chains
        .iter()
        .flat_map(|chain| chain.iter())
        .filter_map(|style| style.message(11))
        .find_map(|props| read(&props))
}

fn code(props: &Message<'_>, field: u32) -> Option<i64> {
    props.varint(field).and_then(|v| i64::try_from(v).ok())
}

/// The character effects of the styles in `chains`.
pub(crate) fn effects(chains: &[&[Message<'_>]]) -> TextEffects {
    let float = |field: u32| first(chains, |p| p.float(field).map(f64::from));
    TextEffects {
        tracking: float(27),
        underline: first(chains, |p| code(p, 11)).and_then(TextLine::from_code),
        strikethrough: first(chains, |p| code(p, 12)).and_then(TextLine::from_code),
        outline: float(19).map(|width| width > 0.0),
        shadow: first(chains, |p| p.message(21)).and_then(|s| crate::iwa_shadow::from_message(&s)),
        script: first(chains, |p| code(p, 10)).and_then(Script::from_code),
        baseline_shift: float(14),
        capitals: first(chains, |p| code(p, 13)).and_then(Capitals::from_code),
        highlight: first(chains, |p| p.message(26)).and_then(|c| crate::iwa_fill::color(&c)),
        language: first(chains, |p| p.string(9).map(str::to_owned)).filter(|l| l != "__none"),
        // Where Keynote 6+ stores ligatures is not known (no deck with them off): ADR 0045.
        ligatures: None,
    }
}

/// The storage's language table (field 19) as `(UTF-16 index, tag)`, in order.
pub(crate) fn languages<'m>(storage: &Message<'m>) -> Vec<(usize, Option<&'m str>)> {
    let Some(table) = storage.message(19) else {
        return Vec::new();
    };
    let entries = table.repeated_messages(1).filter_map(|e| {
        let index = usize::try_from(e.varint(1)?).ok()?;
        Some((index, e.string(2)))
    });
    entries.collect()
}

/// The language in effect at `index`: the last entry at or before it.
pub(crate) fn language_at(table: &[(usize, Option<&str>)], index: usize) -> Option<String> {
    let entry = table.iter().take_while(|(i, _)| *i <= index).last()?;
    entry
        .1
        .filter(|tag| !tag.is_empty() && *tag != "__none")
        .map(str::to_owned)
}

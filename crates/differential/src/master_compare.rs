//! Per-file master verdicts: libetonyek names each slide's master (`librevenge:master-page-name`).
//! Keynote 1-5 masters carry names, compared as such; Keynote 6+ masters are numbered by
//! libetonyek, so there the partition of slides by master is compared.

use std::collections::HashMap;

use keynote::{Generation, Presentation};

use crate::oracle_text::OracleSlide;

/// `(matches, example of the first difference, pin)`.
pub(crate) fn compare_deck(deck: &Presentation, theirs: &[OracleSlide]) -> (bool, Option<String>, String) {
    let ours = deck.slides();
    if ours.len() != theirs.len() {
        let pin = crate::pin::pin(&ours.len(), &theirs.len());
        return (false, Some("slide count differs".into()), pin);
    }
    let our_names: Vec<Option<String>> = ours
        .iter()
        .map(|s| {
            s.master
                .and_then(|m| deck.masters().get(m))
                .and_then(|m| m.name.clone())
        })
        .collect();
    let their_names: Vec<Option<String>> = theirs.iter().map(|s| s.master.clone()).collect();
    let indices: Vec<Option<usize>> = ours.iter().map(|s| s.master).collect();
    let partition = first_use(&indices) == first_use(&their_names);
    // libetonyek makes repeated master names unique with a counter (`Title & Bullets0`).
    let named = || {
        our_names
            .iter()
            .zip(&their_names)
            .all(|(o, t)| same_name(o.as_deref(), t.as_deref()))
    };
    let same = partition && (deck.generation() == Generation::Iwa || named());
    let example = (!same).then(|| format!("ours {our_names:?}, libetonyek {their_names:?}"));
    let pin = crate::pin::pin(&(&our_names, &indices), &their_names);
    (same, example, pin)
}

/// Each slide's master renumbered by first use, so two labellings can be compared.
fn first_use<T: std::hash::Hash + Eq + Clone>(masters: &[Option<T>]) -> Vec<Option<usize>> {
    let mut seen: HashMap<T, usize> = HashMap::new();
    masters
        .iter()
        .map(|m| {
            let next = seen.len();
            m.as_ref().map(|m| *seen.entry(m.clone()).or_insert(next))
        })
        .collect()
}

fn same_name(ours: Option<&str>, theirs: Option<&str>) -> bool {
    match (ours, theirs) {
        (Some(o), Some(t)) => t
            .strip_prefix(o)
            .is_some_and(|rest| rest.chars().all(|c| c.is_ascii_digit())),
        (o, t) => o == t,
    }
}

//! The ratchet: a fact's match count may not drop below its baseline.

pub(crate) fn gate(what: &str, summary: &str, matches: usize, baseline: &str) -> bool {
    println!("{summary}");
    match std::fs::read_to_string(baseline)
        .ok()
        .and_then(|t| crate::report::baseline(&t))
    {
        Some(minimum) if matches < minimum => {
            eprintln!("differential: {matches} {what} matches, below the baseline of {minimum} ({baseline})");
            false
        }
        Some(_) => true,
        None => {
            eprintln!("differential: no `min_matches N` in {baseline}");
            false
        }
    }
}

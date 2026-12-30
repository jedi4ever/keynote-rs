//! `make differential`: our reading of every corpus file vs libetonyek's `.raw` trace.
//! Slide counts go to `reports/slides.md`, slide text to `reports/text.md`; each is gated by
//! its `reports/*-baseline.txt`.

mod comment_compare;
mod corpus;
mod master_compare;
mod oracle_tables;
mod oracle_text;
mod report;
mod table_compare;
mod table_report;
mod table_values;
mod text_compare;
mod text_report;

use std::path::Path;
use std::process::ExitCode;

use corpus::{corpus_files, oracle_slide_count};
use report::{Outcome, Row};

const CORPUS: &str = "corpus/libetonyek-test/testset/Keynote";

fn main() -> ExitCode {
    let root = Path::new(CORPUS);
    if !root.is_dir() {
        eprintln!("differential: {CORPUS} is missing; run `make corpus` first");
        return ExitCode::FAILURE;
    }
    let mut rows = Vec::new();
    let mut text_rows = Vec::new();
    let mut table_rows = Vec::new();
    let mut comment_rows = Vec::new();
    let mut master_rows = Vec::new();
    for (folder, path) in corpus_files(root) {
        let oracle = oracle_slide_count(&path);
        let opened = keynote::open(&path);
        let outcome = match &opened {
            Ok(deck) => Outcome::Read {
                generation: deck.generation().name(),
                slides: deck.slides().len(),
            },
            Err(error) => Outcome::Failed(error.to_string()),
        };
        if let (Ok(deck), Some(theirs)) = (&opened, oracle_text::oracle_slides(&path)) {
            let (same, example) = master_compare::compare_deck(deck, &theirs);
            master_rows.push((folder.clone(), path.clone(), same, example));
            if let Some((verdict, example)) = comment_compare::compare_deck(deck.slides(), &theirs) {
                comment_rows.push(comment_compare::CommentRow {
                    folder: folder.clone(),
                    path: path.clone(),
                    verdict,
                    example,
                });
            }
            let (verdict, example) = text_compare::compare_deck(deck.slides(), &theirs);
            text_rows.push(text_report::TextRow {
                folder: folder.clone(),
                path: path.clone(),
                verdict,
                example,
            });
        }
        if let (Ok(deck), Some(theirs)) = (&opened, oracle_tables::oracle_tables(&path)) {
            let any =
                theirs.iter().any(|t| !t.is_empty()) || deck.slides().iter().any(|s| !s.tables.is_empty());
            if any {
                let (verdict, example) = table_compare::compare_deck(deck.slides(), &theirs);
                table_rows.push(table_report::TableRow {
                    folder: folder.clone(),
                    path: path.clone(),
                    verdict,
                    example,
                });
            }
        }
        rows.push(Row {
            folder,
            path,
            oracle,
            outcome,
        });
    }
    let slides_ok = gate(
        "slide-count matches",
        &report::write(Path::new("reports/slides.md"), &rows),
        rows.iter().filter(|r| r.matches()).count(),
        "reports/slides-baseline.txt",
    );
    let text_ok = gate(
        "slide-text matches",
        &text_report::write(Path::new("reports/text.md"), &text_rows),
        text_report::matches(&text_rows),
        "reports/text-baseline.txt",
    );
    let tables_ok = gate(
        "table matches",
        &table_report::write(Path::new("reports/tables.md"), &table_rows),
        table_report::matches(&table_rows),
        "reports/tables-baseline.txt",
    );
    let comments_ok = gate(
        "comment matches",
        &comment_compare::write(Path::new("reports/comments.md"), &comment_rows),
        comment_compare::matches(&comment_rows),
        "reports/comments-baseline.txt",
    );
    let masters_ok = gate(
        "master matches",
        &report::write_masters(Path::new("reports/masters.md"), &master_rows),
        master_rows.iter().filter(|r| r.2).count(),
        "reports/masters-baseline.txt",
    );
    if slides_ok && text_ok && tables_ok && comments_ok && masters_ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn gate(what: &str, summary: &str, matches: usize, baseline: &str) -> bool {
    println!("{summary}");
    match std::fs::read_to_string(baseline)
        .ok()
        .and_then(|t| report::baseline(&t))
    {
        Some(minimum) if matches < minimum => {
            eprintln!("differential: {matches} {what}, below the baseline of {minimum} ({baseline})");
            false
        }
        Some(_) => true,
        None => {
            eprintln!("differential: no `min_matches N` in {baseline}");
            false
        }
    }
}

//! `make differential`: our slide count per corpus file vs libetonyek's `.raw` trace,
//! written to `reports/slides.md` and gated by `reports/slides-baseline.txt`.

mod corpus;
mod report;

use std::path::Path;
use std::process::ExitCode;

use corpus::{corpus_files, oracle_slide_count};
use report::{Outcome, Row};

const CORPUS: &str = "corpus/libetonyek-test/testset/Keynote";
const REPORT: &str = "reports/slides.md";
const BASELINE: &str = "reports/slides-baseline.txt";

fn main() -> ExitCode {
    let root = Path::new(CORPUS);
    if !root.is_dir() {
        eprintln!("differential: {CORPUS} is missing; run `make corpus` first");
        return ExitCode::FAILURE;
    }
    let rows: Vec<Row> = corpus_files(root)
        .into_iter()
        .map(|(folder, path)| {
            let oracle = oracle_slide_count(&path);
            let outcome = match keynote::open(&path) {
                Ok(deck) => Outcome::Read {
                    generation: deck.generation().name(),
                    slides: deck.slides().len(),
                },
                Err(error) => Outcome::Failed(error.to_string()),
            };
            Row {
                folder,
                path,
                oracle,
                outcome,
            }
        })
        .collect();
    let summary = report::write(Path::new(REPORT), &rows);
    println!("{summary}");
    let matches = rows.iter().filter(|r| r.matches()).count();
    match std::fs::read_to_string(BASELINE)
        .ok()
        .and_then(|t| report::baseline(&t))
    {
        Some(minimum) if matches < minimum => {
            eprintln!("differential: {matches} slide-count matches, below the baseline of {minimum}");
            ExitCode::FAILURE
        }
        Some(_) => ExitCode::SUCCESS,
        None => {
            eprintln!("differential: no baseline in {BASELINE}");
            ExitCode::FAILURE
        }
    }
}

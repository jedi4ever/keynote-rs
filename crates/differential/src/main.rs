//! `make differential`: our reading of every corpus file vs libetonyek's `.raw` trace.
//! Slide counts go to `reports/slides.md`, slide text to `reports/text.md`; each is gated by
//! its `reports/*-baseline.txt`.

mod background_compare;
mod char_compare;
mod comment_compare;
mod comment_frame_compare;
mod corpus;
mod gate;
mod geometry_compare;
mod header_rows_compare;
mod known;
mod list_compare;
mod lock_compare;
mod master_compare;
mod media_compare;
mod metadata_compare;
mod oracle_char_effects;
mod oracle_geometry;
mod oracle_media;
mod oracle_paragraphs;
mod oracle_styles;
mod oracle_tables;
mod oracle_text;
mod paragraph_compare;
mod paragraph_report;
mod parity;
mod parity_report;
mod pin;
mod report;
mod rows;
mod shape_compare;
mod simple_compare;
mod style_compare;
mod table_compare;
mod table_report;
mod table_style_compare;
mod table_values;
mod text_box_compare;
mod text_compare;
mod text_report;
mod write;

use std::path::Path;
use std::process::ExitCode;

use corpus::corpus_files;

const CORPUS: &str = "corpus/libetonyek-test/testset/Keynote";

fn main() -> ExitCode {
    let root = Path::new(CORPUS);
    if !root.is_dir() {
        eprintln!("differential: {CORPUS} is missing; run `make corpus` first");
        return ExitCode::FAILURE;
    }
    let mut rows = rows::Rows::default();
    for (folder, path) in corpus_files(root) {
        rows.add(folder, path);
    }
    if write::write_and_gate(&rows) {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

//! Every comparison's rows, collected per corpus file; `write.rs` writes and gates them.
//! Besides each report's own rows, every fact keeps per-file results with a pin for the
//! parity counts (ADR 0036).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::corpus::oracle_slide_count;
use crate::parity::FileResult;
use crate::report::{Outcome, Row};
use crate::{comment_compare, geometry_compare, master_compare, oracle_geometry, oracle_tables, oracle_text};
use crate::{table_compare, table_report, text_compare, text_report};

pub(crate) type Named = (String, PathBuf, bool, Option<String>);
type Compared = Option<(bool, Option<String>, String)>;

#[derive(Default)]
pub(crate) struct Rows {
    pub slides: Vec<Row>,
    pub text: Vec<text_report::TextRow>,
    pub tables: Vec<table_report::TableRow>,
    pub comments: Vec<comment_compare::CommentRow>,
    pub masters: Vec<Named>,
    pub geometry: Vec<(String, PathBuf, geometry_compare::Verdict, Option<String>)>,
    pub styles: Vec<Named>,
    pub media: Vec<Named>,
    pub backgrounds: Vec<Named>,
    pub lists: Vec<Named>,
    pub shapes: Vec<Named>,
    pub characters: Vec<Named>,
    pub cell_styles: Vec<crate::table_style_compare::CellStyleRow>,
    /// Paragraph layout facts (ADR 0039), by report name.
    pub paragraphs: BTreeMap<&'static str, Vec<Named>>,
    /// Per fact (report name), per file: the parity result.
    pub results: BTreeMap<&'static str, Vec<FileResult>>,
}

impl Rows {
    fn result(
        &mut self,
        fact: &'static str,
        at: (&str, &Path),
        same: bool,
        pin: String,
        example: Option<&str>,
    ) {
        let result = FileResult::file(at.0, at.1, same, pin, example);
        self.results.entry(fact).or_default().push(result);
    }

    /// A same/different fact: its report row and its parity result.
    fn named(&mut self, fact: &'static str, folder: &str, path: &Path, compared: Compared) {
        let Some((same, example, pin)) = compared else {
            return;
        };
        self.result(fact, (folder, path), same, pin, example.as_deref());
        let row = (folder.to_owned(), path.to_path_buf(), same, example);
        match fact {
            "media" => self.media.push(row),
            "shapes" => self.shapes.push(row),
            "lists" => self.lists.push(row),
            "backgrounds" => self.backgrounds.push(row),
            "masters" => self.masters.push(row),
            "characters" => self.characters.push(row),
            _ if crate::paragraph_compare::FACTS.contains(&fact)
                || matches!(fact, "metadata" | "header-rows" | "locks") =>
            {
                self.paragraphs.entry(fact).or_default().push(row);
            }
            _ => self.styles.push(row),
        }
    }

    pub(crate) fn add(&mut self, folder: String, path: PathBuf) {
        let oracle = oracle_slide_count(&path);
        let mut opened = keynote::open(&path);
        let outcome = match &opened {
            Ok(deck) => Outcome::Read {
                generation: deck.generation().name(),
                slides: deck.slides().len(),
            },
            Err(error) => Outcome::Failed(error.to_string()),
        };
        if let Ok(deck) = &mut opened {
            self.compare(&folder, &path, deck);
            let theirs = crate::oracle_media::oracle_media(&path);
            let media = theirs.and_then(|t| crate::media_compare::compare_deck(deck, &t));
            self.named("media", &folder, &path, media);
            let shapes = crate::shape_compare::compare_deck(deck, &path);
            self.named("shapes", &folder, &path, shapes);
            let lists = crate::list_compare::compare_deck(deck, &path);
            self.named("lists", &folder, &path, lists);
            let backgrounds = crate::background_compare::compare_deck(deck, &path);
            self.named("backgrounds", &folder, &path, backgrounds);
            let metadata = crate::metadata_compare::compare_deck(deck, &path);
            self.named("metadata", &folder, &path, metadata);
            let header_rows = crate::header_rows_compare::compare_deck(deck, &path);
            self.named("header-rows", &folder, &path, header_rows);
            let locks = crate::lock_compare::compare_deck(deck, &path);
            self.named("locks", &folder, &path, locks);
        }
        let row = Row {
            folder,
            path,
            oracle,
            outcome,
        };
        if row.oracle.is_some() {
            let ours = match &row.outcome {
                Outcome::Read { slides, .. } => slides.to_string(),
                Outcome::Failed(error) => error.clone(),
            };
            let pin = crate::pin::pin(&ours, &row.oracle);
            let (folder, path, same) = (row.folder.clone(), row.path.clone(), row.matches());
            self.result("slides", (&folder, &path), same, pin, None);
        }
        self.slides.push(row);
    }

    fn compare(&mut self, folder: &str, path: &Path, deck: &keynote::Presentation) {
        let at = (folder, path);
        let (folder, file) = (folder.to_owned(), path.to_path_buf());
        if let Some(theirs) = oracle_text::oracle_slides(path) {
            let masters = master_compare::compare_deck(deck, &theirs);
            self.named("masters", &folder, path, Some(masters));
            if let Some((verdict, example, pin)) = comment_compare::compare_deck(deck.slides(), &theirs) {
                let same = verdict == comment_compare::Verdict::Same;
                self.result("comments", at, same, pin, Some(&example));
                let (folder, path) = (folder.clone(), file.clone());
                self.comments.push(comment_compare::CommentRow {
                    folder,
                    path,
                    verdict,
                    example,
                });
            }
            let (verdict, example, pin) = text_compare::compare_deck(deck.slides(), &theirs);
            let same = verdict == text_compare::Verdict::Match;
            self.result("text", at, same, pin, example.as_deref());
            let (folder, path) = (folder.clone(), file.clone());
            self.text.push(text_report::TextRow {
                folder,
                path,
                verdict,
                example,
            });
        }
        if let Some(theirs) = oracle_tables::oracle_tables(path) {
            // libetonyek prints no Keynote 1 tables: nothing to compare them with (ADR 0030).
            let keynote_1 = deck.generation() == keynote::Generation::Apxl1;
            let any =
                theirs.iter().any(|t| !t.is_empty()) || deck.slides().iter().any(|s| !s.tables.is_empty());
            if any && !keynote_1 {
                let (verdict, example) = table_compare::compare_deck(deck.slides(), &theirs);
                let same = verdict == crate::table_values::CellVerdict::Same;
                self.result("tables", at, same, String::new(), example.as_deref());
                let (folder, path) = (folder.clone(), file.clone());
                self.tables.push(table_report::TableRow {
                    folder,
                    path,
                    verdict,
                    example,
                });
            }
        }
        if let Some(row) = crate::table_style_compare::compare_deck(deck.slides(), &folder, path) {
            let file = FileResult::file(&folder, path, true, String::new(), None).file;
            let (same, total, pin, example) = (row.2, row.3, row.5.clone(), row.4.join("; "));
            let result = FileResult {
                file,
                same,
                total,
                pin,
                example,
            };
            self.results.entry("cell-styles").or_default().push(result);
            self.cell_styles.push(row);
        }
        if let Some(theirs) = crate::oracle_styles::oracle_styles(path) {
            let (same, example) = crate::style_compare::compare_deck(deck.slides(), &theirs);
            self.named("styles", &folder, path, Some((same, example, String::new())));
        }
        if let Some(theirs) = crate::oracle_char_effects::oracle_effects(path) {
            let compared = crate::char_compare::compare_deck(deck.slides(), &theirs);
            self.named("characters", &folder, path, Some(compared));
        }
        if let Some(theirs) = crate::oracle_paragraphs::oracle_paragraphs(path) {
            for fact in crate::paragraph_compare::FACTS {
                let compared = crate::paragraph_compare::compare_deck(fact, deck.slides(), &theirs);
                self.named(fact, &folder, path, compared);
            }
        }
        if let Some(theirs) = oracle_geometry::oracle_geometry(path) {
            let (verdict, example, pin) = geometry_compare::compare_deck(deck, &theirs);
            let same = verdict == geometry_compare::Verdict::Same;
            self.result("geometry", at, same, pin, example.as_deref());
            self.geometry.push((folder, file, verdict, example));
        }
    }
}

//! Every comparison's rows, collected per corpus file, then written and gated.

use std::path::{Path, PathBuf};

use crate::corpus::oracle_slide_count;
use crate::report::{self, Outcome, Row};
use crate::{comment_compare, geometry_compare, master_compare, oracle_geometry, oracle_tables, oracle_text};
use crate::{table_compare, table_report, text_compare, text_report};

#[derive(Default)]
pub(crate) struct Rows {
    slides: Vec<Row>,
    text: Vec<text_report::TextRow>,
    tables: Vec<table_report::TableRow>,
    comments: Vec<comment_compare::CommentRow>,
    masters: Vec<(String, PathBuf, bool, Option<String>)>,
    geometry: Vec<(String, PathBuf, geometry_compare::Verdict, Option<String>)>,
    styles: Vec<(String, PathBuf, bool, Option<String>)>,
    media: Vec<crate::media_compare::MediaRow>,
    backgrounds: Vec<crate::media_compare::MediaRow>,
    lists: Vec<crate::media_compare::MediaRow>,
    shapes: Vec<crate::media_compare::MediaRow>,
    cell_styles: Vec<crate::table_style_compare::CellStyleRow>,
}

impl Rows {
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
            let row = |r: Option<(bool, Option<String>)>| {
                r.map(|(same, ex)| (folder.clone(), path.clone(), same, ex))
            };
            self.media.extend(row(
                theirs.and_then(|t| crate::media_compare::compare_deck(deck, &t))
            ));
            self.shapes
                .extend(row(crate::shape_compare::compare_deck(deck, &path)));
            self.lists
                .extend(row(crate::list_compare::compare_deck(deck, &path)));
            self.backgrounds
                .extend(row(crate::background_compare::compare_deck(deck, &path)));
        }
        self.slides.push(Row {
            folder,
            path,
            oracle,
            outcome,
        });
    }

    fn compare(&mut self, folder: &str, path: &Path, deck: &keynote::Presentation) {
        let (folder, file) = (folder.to_owned(), path.to_path_buf());
        if let Some(theirs) = oracle_text::oracle_slides(path) {
            let (same, example) = master_compare::compare_deck(deck, &theirs);
            self.masters.push((folder.clone(), file.clone(), same, example));
            if let Some((verdict, example)) = comment_compare::compare_deck(deck.slides(), &theirs) {
                let row = comment_compare::CommentRow {
                    folder: folder.clone(),
                    path: file.clone(),
                    verdict,
                    example,
                };
                self.comments.push(row);
            }
            let (verdict, example) = text_compare::compare_deck(deck.slides(), &theirs);
            self.text.push(text_report::TextRow {
                folder: folder.clone(),
                path: file.clone(),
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
                self.tables.push(table_report::TableRow {
                    folder: folder.clone(),
                    path: file.clone(),
                    verdict,
                    example,
                });
            }
        }
        let cells = crate::table_style_compare::compare_deck(deck.slides(), &folder, path);
        self.cell_styles.extend(cells);
        if let Some(theirs) = crate::oracle_styles::oracle_styles(path) {
            let (same, example) = crate::style_compare::compare_deck(deck.slides(), &theirs);
            self.styles.push((folder.clone(), file.clone(), same, example));
        }
        if let Some(theirs) = oracle_geometry::oracle_geometry(path) {
            let (verdict, example) = geometry_compare::compare_deck(deck, &theirs);
            self.geometry.push((folder, file, verdict, example));
        }
    }

    /// Writes every report; `false` if any count is below its baseline.
    pub(crate) fn write_and_gate(&self) -> bool {
        let same_geometry = self
            .geometry
            .iter()
            .filter(|r| r.2 == geometry_compare::Verdict::Same)
            .count();
        let gates = [
            (
                "slide-count",
                report::write(Path::new("reports/slides.md"), &self.slides),
                self.slides.iter().filter(|r| r.matches()).count(),
                "slides",
            ),
            (
                "slide-text",
                text_report::write(Path::new("reports/text.md"), &self.text),
                text_report::matches(&self.text),
                "text",
            ),
            (
                "table",
                table_report::write(Path::new("reports/tables.md"), &self.tables),
                table_report::matches(&self.tables),
                "tables",
            ),
            (
                "comment",
                comment_compare::write(Path::new("reports/comments.md"), &self.comments),
                comment_compare::matches(&self.comments),
                "comments",
            ),
            (
                "master",
                report::write_masters(Path::new("reports/masters.md"), &self.masters),
                self.masters.iter().filter(|r| r.2).count(),
                "masters",
            ),
            (
                "geometry",
                report::write_geometry(Path::new("reports/geometry.md"), &self.geometry),
                same_geometry,
                "geometry",
            ),
            (
                "style",
                report::write_styles(Path::new("reports/styles.md"), &self.styles),
                self.styles.iter().filter(|r| r.2).count(),
                "styles",
            ),
            (
                "media",
                crate::media_compare::write(Path::new("reports/media.md"), &self.media),
                self.media.iter().filter(|r| r.2).count(),
                "media",
            ),
        ];
        let titled = [
            ("shapes", "Shape paths vs libetonyek", SHAPES, &self.shapes),
            ("lists", "List items vs libetonyek", LISTS, &self.lists),
            (
                "backgrounds",
                "Slide backgrounds vs libetonyek",
                BACKGROUNDS,
                &self.backgrounds,
            ),
        ]
        .map(|(name, title, about, rows)| {
            let path = format!("reports/{name}.md");
            let summary = crate::media_compare::write_titled(Path::new(&path), title, about, name, rows);
            (name, summary, rows.iter().filter(|r| r.2).count(), name)
        });
        let (cells, same_cells) =
            crate::table_style_compare::write(Path::new("reports/cell-styles.md"), &self.cell_styles);
        let cells = ("cell-style", cells, same_cells, "cell-styles");
        let mut ok = true;
        for (what, summary, matches, name) in gates.into_iter().chain(titled).chain([cells]) {
            ok &= crate::gate::gate(what, &summary, matches, &format!("reports/{name}-baseline.txt"));
        }
        ok
    }
}

const SHAPES: &str = "Per Keynote 6+ file (masters excluded) every shape's path in whole points, in order.";
const LISTS: &str = "Per file (masters excluded) every list item with a visible label: level and label kind. For Keynote 2-5 files the label of the level above is compared: libetonyek reads the bullet one level off (ADR 0026).";
const BACKGROUNDS: &str = "Keynote 2+ files; per slide the fill kind and its colours (or picture hash).";

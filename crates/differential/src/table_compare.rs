//! Per-file table verdicts: same tables per slide, same size, covered cells, spans, values.

use keynote::{CellValue, Slide};

use crate::oracle_tables::OracleTable;
use crate::table_values::{compare_value, CellVerdict};

/// The worst cell verdict over all tables of the deck, with a short example of the first
/// difference. `Different` also covers a different number of tables or a different size.
pub(crate) fn compare_deck(ours: &[Slide], theirs: &[Vec<OracleTable>]) -> (CellVerdict, Option<String>) {
    if ours.len() != theirs.len() {
        return (CellVerdict::Different, Some("slide count differs".into()));
    }
    let mut worst = CellVerdict::Same;
    let mut example = None;
    let mut note = |verdict: CellVerdict, text: String, worst: &mut CellVerdict| {
        if verdict > *worst {
            *worst = verdict;
            example = Some(text);
        }
    };
    for (index, (slide, oracle)) in ours.iter().zip(theirs).enumerate() {
        if slide.tables.len() != oracle.len() {
            let text = format!(
                "slide {}: {} tables vs {}",
                index + 1,
                slide.tables.len(),
                oracle.len()
            );
            note(CellVerdict::Different, text, &mut worst);
            continue;
        }
        for (table, rows) in slide.tables.iter().zip(oracle) {
            let columns = rows.iter().map(Vec::len).max().unwrap_or(0);
            if table.rows != rows.len() || table.columns != columns {
                let text = format!(
                    "slide {}: {}x{} vs {}x{}",
                    index + 1,
                    table.rows,
                    table.columns,
                    rows.len(),
                    columns
                );
                note(CellVerdict::Different, text, &mut worst);
                continue;
            }
            for (r, row) in rows.iter().enumerate() {
                for (c, cell) in row.iter().enumerate() {
                    let Some(our_cell) = table.cell(r, c) else {
                        continue;
                    };
                    // libetonyek prints Keynote 2-3 cells under a merge as empty, uncovered cells
                    // (Keynote 4+ ones as covered); accepted everywhere, see reports/tables.md.
                    let empty_for_covered =
                        our_cell.value == CellValue::Covered && !cell.covered && cell.text.trim().is_empty();
                    let verdict = if empty_for_covered {
                        CellVerdict::Same
                    } else if cell.covered || our_cell.value == CellValue::Covered {
                        if cell.covered == (our_cell.value == CellValue::Covered) {
                            CellVerdict::Same
                        } else {
                            CellVerdict::Different
                        }
                    } else if (our_cell.row_span, our_cell.column_span) != (cell.row_span, cell.column_span) {
                        CellVerdict::Different
                    } else {
                        compare_value(&our_cell.value, &cell.text)
                    };
                    let text = format!(
                        "slide {} cell {r},{c}: ours {:?}, libetonyek {:?}",
                        index + 1,
                        our_cell.value,
                        cell.text
                    );
                    note(verdict, text, &mut worst);
                }
            }
        }
    }
    (worst, example)
}

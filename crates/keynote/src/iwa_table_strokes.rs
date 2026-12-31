//! Keynote 6+ table grid lines (facts: `docs/format/keynote-iwa.md`, "Table styles"): the
//! table style's strokes by area, then strokes of a cell's own style (10 top, 11 right,
//! 12 bottom, 13 left), then the model's custom strokes (field 49, 6305).

use std::collections::HashMap;

use iwork_core::protobuf::Message;
use iwork_core::ObjectStore;

use crate::iwa_shape::stroke;
use crate::iwa_table_style::reference;
use crate::table_strokes::{AreaStrokes, TableStrokes};
use crate::{GridLines, Stroke, Table};

const STROKE_SIDECAR_TYPE: u32 = 6305;
const STROKE_LAYER_TYPE: u32 = 6306;

/// Table style stroke `field`: `None` when no style stores it or it is stored empty.
fn slot(properties: &[Message<'_>], field: u32) -> Option<Stroke> {
    properties
        .iter()
        .find_map(|p| p.message(field))
        .and_then(|s| stroke(&s))
}

/// Whether visibility switch `field` (a varint) is on: only a stored 0 turns lines off.
fn shown(properties: &[Message<'_>], field: u32) -> bool {
    properties.iter().find_map(|p| p.varint(field)) != Some(0)
}

/// The roles read from table style properties (46 header row separator, 47 header row
/// border, 50 header column border, 51 header column separator, 53 lines between header
/// column cells, 55 footer border, 58 / 59 body horizontal / vertical border, 60 / 61 body
/// horizontal / vertical lines). Other slots are not identified and draw nothing. Switches
/// (0 = hidden): 33 body vertical lines, 34 body horizontal lines, 38 the outline (every
/// border), 43 / 44 lines between header column cells.
fn table_strokes(properties: &[Message<'_>]) -> TableStrokes {
    let s = |field| slot(properties, field);
    let outline = shown(properties, 38);
    let edge = |field| if outline { s(field) } else { None };
    let border = |field| AreaStrokes {
        border_horizontal: edge(field),
        border_vertical: edge(field),
        ..AreaStrokes::default()
    };
    let when = |switch, field| if shown(properties, switch) { s(field) } else { None };
    TableStrokes {
        body: AreaStrokes {
            inner_horizontal: when(34, 60),
            inner_vertical: when(33, 61),
            border_horizontal: edge(58),
            border_vertical: edge(59),
            separator: None,
        },
        header_row: AreaStrokes {
            separator: s(46),
            ..border(47)
        },
        header_column: AreaStrokes {
            separator: s(51),
            inner_horizontal: when(43, 53).and(when(44, 53)),
            ..border(50)
        },
        footer: border(55),
    }
}

/// The grid lines of `table` (its areas already set).
pub(crate) fn lines(
    store: &ObjectStore,
    model: &Message<'_>,
    table_style: &[Message<'_>],
    own: &HashMap<(usize, usize), Vec<Message<'_>>>,
    table: &Table,
) -> GridLines {
    let mut lines = table_strokes(table_style).lines(&table.style, table.rows, table.columns);
    let mut cells: Vec<_> = own.iter().collect();
    cells.sort_by_key(|(at, _)| **at);
    for (&(row, column), props) in cells {
        let edge = |field| props.iter().find_map(|p| p.message(field)).map(|s| stroke(&s));
        if let Some(s) = edge(10) {
            lines.set_horizontal(row, column, s);
        }
        if let Some(s) = edge(12) {
            lines.set_horizontal(row + 1, column, s);
        }
        if let Some(s) = edge(13) {
            lines.set_vertical(column, row, s);
        }
        if let Some(s) = edge(11) {
            lines.set_vertical(column + 1, row, s);
        }
    }
    custom_strokes(store, model, table.rows.max(table.columns), &mut lines);
    lines
}

/// Custom strokes: sidecar fields 4 left, 5 right, 6 top, 7 bottom list layers (6306)
/// `{1: column or row, 2: runs {1: first row or column, 2: length, 3: stroke, 4: order}}`;
/// runs are applied in `order`, later ones on top; a run is cut to `cap` segments.
fn custom_strokes(store: &ObjectStore, model: &Message<'_>, cap: usize, lines: &mut GridLines) {
    let message = |id: Option<u64>, type_id: u32| {
        id.and_then(|id| store.get(id))
            .filter(|o| o.type_id() == Some(type_id))
            .and_then(|o| o.message(0))
    };
    let Some(sidecar) = message(reference(model, 49), STROKE_SIDECAR_TYPE) else {
        return;
    };
    let mut runs = Vec::new();
    for side in 4..=7u32 {
        for layer in sidecar.repeated_messages(side) {
            let Some(layer) = message(layer.varint(1), STROKE_LAYER_TYPE) else {
                continue;
            };
            let Some(index) = layer.varint(1).and_then(|i| usize::try_from(i).ok()) else {
                continue;
            };
            for run in layer.repeated_messages(2) {
                let number = |f| run.varint(f).and_then(|v| usize::try_from(v).ok());
                let (Some(start), Some(length)) = (number(1), number(2)) else {
                    continue;
                };
                let order = run.varint(4).unwrap_or(0);
                runs.push((
                    order,
                    side,
                    index,
                    start,
                    length.min(cap),
                    run.message(3).and_then(|s| stroke(&s)),
                ));
            }
        }
    }
    runs.sort_by_key(|r| r.0);
    for (_, side, index, start, length, stroke) in runs {
        for at in start..start.saturating_add(length) {
            match side {
                4 => lines.set_vertical(index, at, stroke.clone()),
                5 => lines.set_vertical(index + 1, at, stroke.clone()),
                6 => lines.set_horizontal(index, at, stroke.clone()),
                _ => lines.set_horizontal(index + 1, at, stroke.clone()),
            }
        }
    }
}

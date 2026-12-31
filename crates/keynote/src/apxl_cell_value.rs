//! Values of Keynote 4 (long names) and Keynote 5 (short names) table cells.

use crate::apxl_text::body_paragraphs;
use crate::xml_tree::Element;
use crate::{calendar, CellValue};

/// A cell's `row-span` / `col-span`, 1 when absent or not a positive number.
pub(crate) fn span(element: &Element, name: &str) -> u32 {
    element
        .attribute(name)
        .and_then(|v| v.parse().ok())
        .filter(|v| *v >= 1)
        .unwrap_or(1)
}

/// The value by element name: `g`/`generic-cell` empty, `s`/`span-cell` covered,
/// `n`/`number-cell`, `d`/`date-cell`, `du`/`duration-cell`, `b`/`bool-cell`,
/// `t`/`text-cell`, and `f`/`formula-cell` with its stored result (`r`/`result-cell`
/// holding `rn`, `rt`, `rd`, `rb`, ... or `result-number-cell`, ...). Anything else, or a
/// value that does not parse, is [`CellValue::Unread`].
pub(crate) fn cell_value(element: &Element) -> CellValue {
    value_by_name(&element.name, element)
}

fn value_by_name(name: &str, element: &Element) -> CellValue {
    let number = |names: &[&str]| {
        names
            .iter()
            .find_map(|n| element.attribute(n))
            .and_then(|v| v.parse::<f64>().ok())
    };
    let value = match name {
        "g" | "generic-cell" => Some(CellValue::Empty),
        "s" | "span-cell" => Some(CellValue::Covered),
        "n" | "number-cell" => number(&["v", "value"]).map(CellValue::Number),
        "du" | "duration-cell" => number(&["du", "value"]).map(CellValue::Duration),
        // A boolean without a value is false (corpus: dir 5 `table-format.key`, `=NOT(TRUE())`).
        "b" | "bool-cell" => Some(CellValue::Bool(number(&["v", "value"]).is_some_and(|v| v != 0.0))),
        "d" | "date-cell" => element.attribute("cell-date").and_then(date).map(CellValue::Date),
        "t" | "text-cell" => cell_text(element).map(CellValue::Text),
        "f" | "formula-cell" => formula_result(element),
        _ => None,
    };
    value.unwrap_or(CellValue::Unread)
}

/// Keynote 5 stores seconds since 2001-01-01; Keynote 4 an ISO 8601 date.
fn date(text: &str) -> Option<f64> {
    text.parse::<f64>().ok().or_else(|| calendar::from_iso(text))
}

/// `ct` / `cell-text`: an `s` / `string` attribute, or rich text in `so` / `cell-storage`.
fn cell_text(element: &Element) -> Option<String> {
    let holder = element
        .elements()
        .find(|c| c.name == "ct" || c.name == "cell-text")?;
    if let Some(text) = holder.attribute("s").or_else(|| holder.attribute("string")) {
        return Some(text.to_owned());
    }
    Some(body_paragraphs(rich_storage(element)?).join("\n"))
}

/// The `so` / `cell-storage` (a text body) of a text cell holding rich text.
pub(crate) fn rich_storage(element: &Element) -> Option<&Element> {
    let holder = element
        .elements()
        .find(|c| c.name == "ct" || c.name == "cell-text")?;
    holder
        .elements()
        .find(|c| c.name == "so" || c.name == "cell-storage")
}

/// The formula text of a formula cell: Keynote 5 `fo fs`, Keynote 4
/// `formula/formula-string string`.
pub(crate) fn formula_text(element: &Element) -> Option<String> {
    let formula = element
        .elements()
        .find(|c| c.name == "fo" || c.name == "formula")?;
    if let Some(text) = formula.attribute("fs") {
        return Some(text.to_owned());
    }
    let string = formula.elements().find(|c| c.name == "formula-string")?;
    string.attribute("string").map(str::to_owned)
}

/// The stored result of a formula: the child of `r` / `result-cell`, read as the plain cell
/// it describes (`rn` as `n`, `result-number-cell` as `number-cell`). No result is unread.
fn formula_result(element: &Element) -> Option<CellValue> {
    let result = element
        .elements()
        .find(|c| c.name == "r" || c.name == "result-cell")?;
    let value = result.elements().next()?;
    let plain = match value.name.strip_prefix("result-") {
        Some(long) => long.to_owned(),
        None => value.name.strip_prefix('r')?.to_owned(),
    };
    Some(value_by_name(&plain, value))
}
